# Redis Clone

Một implementation đơn giản của Redis server bằng Rust, hỗ trợ các lệnh cơ bản.

## Tính năng

- **PING**: Kiểm tra kết nối
- **SET**: Lưu key-value vào storage
- **GET**: Lấy giá trị theo key
- **DEL**: Xóa một hoặc nhiều keys
- **EXISTS**: Kiểm tra sự tồn tại của keys
- **KEYS**: Liệt kê tất cả keys (hỗ trợ pattern matching với `*`)

## Hỗ trợ RESP Protocol

Server sử dụng RESP (Redis Serialization Protocol) để giao tiếp với clients, tương thích với các Redis clients tiêu chuẩn.

## Cài đặt và chạy

### Yêu cầu

- Rust 1.70+ và Cargo

### Chạy server

```bash
cargo run
```

Server sẽ lắng nghe trên `127.0.0.1:6379` (port mặc định của Redis).

### Sử dụng với redis-cli

```bash
# Kết nối đến server
redis-cli -h 127.0.0.1 -p 6379

# Các lệnh ví dụ:
> PING
PONG

> SET mykey "Hello World"
OK

> GET mykey
"Hello World"

> SET key1 "value1" PX 5000
OK

> EXISTS mykey key1
(integer) 2

> DEL mykey
(integer) 1

> KEYS *
1) "key1"
```

## Cấu trúc dự án

Dự án được tổ chức theo cấu trúc module rõ ràng, dễ mở rộng:

```
redis-clone/
├── Cargo.toml                # Project manifest
├── README.md                  # Tài liệu hướng dẫn
├── ARCHITECTURE.md            # Tài liệu kiến trúc chi tiết
├── examples/                  # Ví dụ sử dụng
│   └── basic_usage.rs
└── src/
    ├── lib.rs                 # Library root, export các module chính
    ├── config.rs              # Configuration management
    ├── bin/
    │   └── redis-clone.rs     # Binary entry point
    ├── protocol/              # Module xử lý giao thức
    │   ├── mod.rs
    │   └── resp.rs            # RESP (Redis Serialization Protocol) parser
    ├── storage/               # Module quản lý dữ liệu
    │   ├── mod.rs
    │   └── engine.rs          # In-memory storage engine với TTL
    ├── commands/              # Module xử lý lệnh
    │   ├── mod.rs
    │   └── handler.rs         # Command handlers
    └── server/                # Module server
        ├── mod.rs
        └── tcp.rs             # TCP server implementation
```

### Kiến trúc module

- **protocol/**: Xử lý RESP protocol, có thể mở rộng thêm các protocol khác (HTTP, gRPC)
- **storage/**: Storage engine, có thể thay thế bằng persistent storage (RocksDB, SQLite)
- **commands/**: Command handlers, dễ dàng thêm lệnh mới
- **server/**: Server implementation, có thể mở rộng thêm HTTP/gRPC server
- **config/**: Quản lý cấu hình, dễ dàng thay đổi settings

Xem thêm chi tiết trong [ARCHITECTURE.md](./ARCHITECTURE.md)

## Lưu ý

- Storage là in-memory, dữ liệu sẽ mất khi server restart
- Hỗ trợ TTL (Time To Live) với options `EX` (seconds) và `PX` (milliseconds)
- Pattern matching trong KEYS chỉ hỗ trợ wildcard `*` cơ bản
