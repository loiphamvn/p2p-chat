# P2P Chat & Trading Project Plan

This document outlines the roadmap for building a decentralized, peer-to-peer (P2P) mobile application, evolving from a communication platform to an asset exchange.

## 1. Project Overview
The project aims to create a mobile app that allows direct device-to-device interaction without centralized intermediaries. 

### Phases
*   **Phase 1: P2P Chat**
    *   Focus on Node Discovery and NAT Traversal.
    *   Secure, encrypted direct messaging.
*   **Phase 2: P2P Trading**
    *   Crypto wallet integration.
    *   Atomic Swaps via Hashed Timelock Contracts (HTLC).

## 2. Technical Stack
| Layer | Technology | Rationale |
| :--- | :--- | :--- |
| **UI Layer** | Flutter (Dart) | Cross-platform, smooth UI, high productivity. |
| **Logic/P2P Layer**| Rust | Performance, memory safety, strong P2P & Crypto ecosystem. |
| **Bridge** | `flutter_rust_bridge` | Efficient FFI-based communication between Dart and Rust. |
| **Networking** | `libp2p` (TCP/QUIC) | Industry standard. **QUIC** is preferred for mobile stability. |
| **Relay** | `AutoRelay` / `Circuit Relay v2`| Essential for NAT traversal on Mobile/4G networks. |
| **Storage** | Hive / ObjectBox | Fast local NoSQL storage for chat logs and keys. |
| **Security** | Biometric Storage | Hardware-backed security for private keys. |

## 3. Implementation Roadmap

### Step 1: Environment & Project Setup
- [ ] Initialize Flutter project.
- [ ] Initialize Rust workspace.
- [ ] Configure `flutter_rust_bridge` boilerplate.

### Step 2: Core P2P Networking (Rust)
- [ ] Implement `libp2p` swarm with MDNS (local) and **QUIC** (mobile) transports.
- [ ] Configure **Circuit Relay v2** client and **AutoRelay** for connectivity.
- [ ] Set up Noise protocol for encryption.
- [ ] Create a "Ping/Pong" or "Hello Word" message handler in Rust.

### Step 3: Flutter Integration
- [ ] Create a basic UI to toggle the P2P node.
- [ ] Display the local PeerID and status (Connected/Disconnected).
- [ ] Trigger the Rust "Ping" function from Flutter and display the result.

### Step 4: Messaging & Discovery
- [ ] Implement DHT (Kademlia) for discovery outside local networks.
- [ ] Implement **Relay Service Fallback** when direct P2P fails (via 4G/5G).
- [ ] Implement Gossipsub or Request-Response patterns for chat messages.
- [ ] Integrate local storage (Hive) to save conversation history.

### Step 5: Trading Foundation (Phase 2 Prep)
- [ ] Integrate Rust-based crypto libraries (e.g., `secp256k1`).
- [ ] Wallet generation and storage logic.

---
**Next Immediate Task:** Initialize the project structure with Flutter and Rust.
