# P2P Chat Demo (CLI)

Đây là bản demo giải lập chat Peer-to-Peer sử dụng Rust và thư viện `libp2p`.

## Các công nghệ sử dụng
- **Transport:** TCP
- **Security:** Noise Protocol (Mã hóa E2E)
- **Multiplexing:** Yamux
- **Discovery:** MDNS (Tự động tìm kiếm trong mạng LAN/Máy local)
- **Messaging:** Gossipsub (Topic: `p2p-chat`)

## Cách chạy bản demo

Để giả lập hai người chat với nhau trên cùng một máy, bạn cần mở **2 cửa sổ Terminal**:

### Cửa sổ 1 (Peer A):
```bash
# Nếu lệnh 'cargo' không chạy được, hãy dùng đường dẫn tuyệt đối sau:
C:\Users\loiptx\.cargo\bin\cargo.exe run --manifest-path demo/p2p-chat-demo/Cargo.toml
```

### Cửa sổ 2 (Peer B):
```bash
# Mở một terminal mới và chạy tương tự:
C:\Users\loiptx\.cargo\bin\cargo.exe run --manifest-path demo/p2p-chat-demo/Cargo.toml
```

## Lưu ý về Môi trường (System PATH)
Nếu bạn muốn gõ lệnh `cargo` trực tiếp mà không cần đường dẫn dài, hãy thêm thư mục sau vào biến môi trường `PATH` của Windows:
`C:\Users\loiptx\.cargo\bin`

**Cách làm nhanh trên Windows (PowerShell):**
```powershell
[System.Environment]::SetEnvironmentVariable("Path", $env:Path + ";C:\Users\loiptx\.cargo\bin", "User")
```
*(Sau đó hãy tắt và mở lại Terminal để thay đổi có hiệu lực)*

## 🆘 Khắc phục lỗi "unable to get packages from source" (Windows 10)

Lỗi này thường do mạng bị chặn hoặc vấn đề về SSL trên Windows. Bạn hãy thử các cách sau theo thứ tự:

### Cách 1: Sử dụng Sparse Registry (Khuyên dùng - Nhanh và ổn định nhất)
Từ phiên bản Cargo mới, bạn nên dùng giao thức "sparse" để tránh tải toàn bộ index qua Git. Chạy lệnh này:
```powershell
$env:CARGO_REGISTRIES_CRATES_IO_PROTOCOL = "sparse"; C:\Users\loiptx\.cargo\bin\cargo.exe run --manifest-path e:\Duong.Le\p2p-demo\demo\p2p-chat-demo\Cargo.toml
```

### Cách 2: Kiểm tra Proxy (Nếu máy bạn dùng Proxy công ty)
Nếu bạn có dùng Proxy, hãy thiết lập cho Cargo:
```powershell
$env:HTTP_PROXY = "http://your-proxy:port"
$env:HTTPS_PROXY = "http://your-proxy:port"
```

### Cách 4: Sửa lỗi "failed to parse the edition key" (Cập nhật Rust)
Nếu bạn thấy lỗi này, nghĩa là phiên bản Rust của bạn quá cũ để hiểu các thư viện mới (ví dụ: Edition 2021). Bạn cần cập nhật Rust lên bản mới nhất:

Chạy lệnh này trong PowerShell:
```powershell
C:\Users\loiptx\.cargo\bin\rustup.exe update
```
*(Sau khi update xong, hãy thử lại lệnh chạy demo ở Cách 1)*

### Cách 5: Xóa Cache nếu vẫn lỗi
Nếu đã update mà vẫn báo lỗi parse, hãy thử xóa thư mục cache của Cargo và chạy lại:
`rmdir /s /q C:\Users\loiptx\.cargo\registry`

## Cách kiểm tra
1. Khi cả hai node đều chạy, chúng sẽ tự động tìm thấy nhau qua MDNS (In ra dòng `Đã tìm thấy peer mới`).
2. Gõ nội dung bất kỳ ở Terminal 1 và nhấn Enter.
3. Terminal 2 sẽ hiển thị tin nhắn kèm theo PeerID của người gửi.
4. Thử ngược lại từ Terminal 2 sang Terminal 1.

> [!NOTE]
> Lần đầu chạy `cargo run` sẽ mất vài phút để tải và biên dịch các thư viện phụ thuộc.
