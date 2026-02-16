# Qwak TODOs

## Future / Optional Features
- [ ] **SSH Key Peer Authentication:** 
  - Each channel generates a key pair.
  - Users authenticate channel identity via public keys obtained out of band.
  - Implement a "Lobby" system:
    - Unauthenticated users can interact via text, voice, and video.
    - Allows users to establish trust and exchange public keys.
  - High-Privilege Rooms:
    - Accessible only once users have exchanged public keys.
  - Key Facilitation:
    - If Alice <-> Bob and Bob <-> Charlie have exchanged keys, Bob can facilitate the exchange between Alice and Charlie.
