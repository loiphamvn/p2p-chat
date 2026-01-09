use futures::stream::StreamExt;
use libp2p::{
    core::upgrade,
    gossipsub, mdns, noise,
    swarm::{NetworkBehaviour, SwarmEvent},
    tcp, yamux, Multiaddr, Transport,
};
use std::collections::hash_map::DefaultHasher;
use std::error::Error;
use std::hash::{Hash, Hasher};
use std::time::Duration;
use tokio::io::{self, AsyncBufReadExt};

// Định nghĩa hành vi của mạng lưới (Network Behaviour)
// Kết hợp Gossipsub (truyền tin) và Mdns (tìm kiếm node cục bộ)
#[derive(NetworkBehaviour)]
struct MyBehaviour {
    gossipsub: gossipsub::Behaviour,
    mdns: mdns::tokio::Behaviour,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    env_logger::init();

    // 1. Khởi tạo Swarm (Quản lý kết nối)
    let mut swarm = libp2p::SwarmBuilder::with_new_identity()
        .with_tokio()
        .with_tcp(
            tcp::Config::default(),
            noise::Config::new,
            yamux::Config::default,
        )?
        .with_behaviour(|key| {
            // Cấu hình Gossipsub
            let message_id_fn = |message: &gossipsub::Message| {
                let mut s = DefaultHasher::new();
                message.data.hash(&mut s);
                gossipsub::MessageId::from(s.finish().to_string())
            };

            let gossipsub_config = gossipsub::ConfigBuilder::default()
                .heartbeat_interval(Duration::from_secs(10))
                .validation_mode(gossipsub::ValidationMode::Strict)
                .message_id_fn(message_id_fn)
                .build()
                .map_err(|msg| io::Error::new(io::ErrorKind::Other, msg))?;

            let gossipsub = gossipsub::Behaviour::new(
                gossipsub::MessageAuthenticity::Signed(key.clone()),
                gossipsub_config,
            )?;

            // Cấu hình MDNS (Tìm kiếm peers trong mạng LAN)
            let mdns = mdns::tokio::Behaviour::new(mdns::Config::default(), key.public().to_peer_id())?;

            Ok(MyBehaviour { gossipsub, mdns })
        })?
        .with_swarm_config(|c| c.with_idle_connection_timeout(Duration::from_secs(60)))
        .build();

    // 2. Subscribe vào topic "p2p-chat"
    let topic = gossipsub::IdentTopic::new("p2p-chat");
    swarm.behaviour_mut().gossipsub.subscribe(&topic)?;

    // 3. Đọc dữ liệu từ bàn phím (stdin)
    let mut stdin = io::BufReader::new(io::stdin()).lines();

    // 4. Lắng nghe trên một địa chỉ ngẫu nhiên
    swarm.listen_on("/ip4/0.0.0.0/tcp/0".parse()?)?;

    println!("--- P2P Chat Demo ---");
    println!("Local PeerID: {:?}", swarm.local_peer_id());
    println!("Đang tìm kiếm các peer khác trong mạng...");
    println!("Gõ nội dung và nhấn Enter để gửi tin nhắn:");

    // 5. Vòng lặp sự kiện chính
    loop {
        tokio::select! {
            // Nhận message từ bàn phím
            line = stdin.next_line() => {
                let line = line?.expect("Stdin closed");
                if let Err(e) = swarm.behaviour_mut().gossipsub.publish(topic.clone(), line.as_bytes()) {
                    println!("Lỗi khi gửi tin nhắn: {:?}", e);
                }
            }
            // Xử lý các sự kiện mạng
            event = swarm.select_next_some() => match event {
                SwarmEvent::Behaviour(MyBehaviourEvent::Mdns(mdns::Event::Discovered(list))) => {
                    for (peer_id, _multiaddr) in list {
                        println!("Đã tìm thấy peer mới: {:?}", peer_id);
                        swarm.behaviour_mut().gossipsub.add_explicit_peer(&peer_id);
                    }
                },
                SwarmEvent::Behaviour(MyBehaviourEvent::Mdns(mdns::Event::Expired(list))) => {
                    for (peer_id, _multiaddr) in list {
                        println!("Peer đã offline: {:?}", peer_id);
                        swarm.behaviour_mut().gossipsub.remove_explicit_peer(&peer_id);
                    }
                },
                SwarmEvent::Behaviour(MyBehaviourEvent::Gossipsub(gossipsub::Event::Message {
                    propagation_source: peer_id,
                    message_id: _id,
                    message,
                })) => {
                    println!("> [{:?}]: {}", peer_id, String::from_utf8_lossy(&message.data));
                },
                SwarmEvent::NewListenAddr { address, .. } => {
                    println!("Đang lắng nghe tại: {:?}", address);
                },
                _ => {}
            }
        }
    }
}
