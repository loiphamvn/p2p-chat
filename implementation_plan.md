# Scientific Implementation Plan: P2P Chat & Trading

> [!NOTE]
> Đây là bản kế hoạch chi tiết được xây dựng dựa trên nguyên tắc khoa học: Chia nhỏ vấn đề, ưu tiên hạ tầng, và dự phòng rủi ro.

## 1. Kiến trúc hệ thống (Architecture)
Hệ thống tuân thủ mô hình **Layered Architecture**:
- **Application Layer (Flutter):** UI/UX, Quản lý trạng thái giao diện.
- **Abstraction Layer (Bridge):** Chuyển đổi dữ liệu Dart <-> Rust.
- **Protocol Layer (Rust/libp2p):** Xử lý giao thức mạng, mã hóa, NAT traversal.
- **Data Layer (Rust/SQLite):** Lưu trữ tin nhắn và khóa bí mật.

## 2. Lộ trình triển khai (Implementation Roadmap)

### Giai đoạn 1: Thiết lập Core và Bảo mật Transport
1. **P2P Node Identity:** Khởi tạo Ed25519 Keypair và PeerId bền vững.
2. **Multi-Transport:** Cấu hình đồng thời QUIC (UDP) và TCP.
3. **Encryption:** Áp dụng Noise Protocol (Standard: Noise_XX_25519_ChaChaPoly_SHA256).

### Giai đoạn 2: Khả năng kết nối (Connectivity)
1. **Hạ tầng mồi (Bootstrapping):** Thiết lập danh sách các IP/DNS mồi.
2. **NAT Traversal:** 
   - Tích hợp AutoNAT để xác định loại NAT.
   - Triển khai Circuit Relay v2 (Client mode).
   - Kỹ thuật Hole Punching (DCUtR).

### Giai đoạn 3: Giao tiếp và Dữ liệu
1. **Peer Discovery:** Kết hợp Kademlia DHT và MDNS.
2. **Messaging Patterns:** 
   - Request-Response cho Chat riêng tư.
   - Gossipsub cho thông báo trạng thái mạng.
3. **Storage:** Mã hóa cơ sở dữ liệu local (SQLCipher hoặc tương đương).

### Giai đoạn 4: Tích hợp Frontend và Trading
1. **FFI Bridge:** Xây dựng các Stream để đẩy dữ liệu realtime từ Rust lên Flutter.
2. **Trading Logic:** 
   - Tích hợp thư viện Crypto.
   - Xây dựng State Machine cho Atomic Swaps (Proposed: Hash Time-Locked Contracts).

## 3. Quản lý rủi ro kỹ thuật
- **Vấn đề mất kết nối:** Tự động reconnect với chiến lược Exponential Backoff.
- **Vấn đề Pin:** Tối ưu hóa polling interval của DHT và sử dụng Push Notification trigger.
- **Vấn đề bảo mật:** Toàn bộ tin nhắn được mã hóa E2E, khóa riêng tư không bao giờ rời khỏi thiết bị.

---
*Kế hoạch này sẽ được cập nhật liên tục dựa trên kết quả triển khai thực tế.*
