# Netuner for Android

\<p align="center">   \<img src="app/src/main/res/drawable/ic_launcher_foreground.xml" width="100" alt="Netuner" /> \</p>

\<h3 align="center">Your networks. Working together.\</h3>

\<p align="center">   Bring Wi-Fi, mobile data and other available network connections together. \</p>

\<p align="center">
&#x20; \<a href="[https://github.com/rishabhnjadhav/netuner-android/releases](https://github.com/rishabhnjadhav/netuner-android/releases)">Downloads\</a> ·
&#x20; \<a href="[https://github.com/rishabhnjadhav/netuner-android/issues](https://github.com/rishabhnjadhav/netuner-android/issues)">Issues\</a> ·
&#x20; \<a href="[https://github.com/rishabhnjadhav/netuner](https://github.com/rishabhnjadhav/netuner)">Desktop\</a>
\</p>

---

## What is Netuner?

Netuner is an Android multi-network manager designed to use multiple available internet connections simultaneously.

It uses Android's VPN framework and a native Rust networking engine to distribute connections across network interfaces, monitor their availability and handle network failures.

Whether you're connected to Wi-Fi, mobile data or Ethernet, Netuner helps make better use of your available connections.

## Features

- **Multi-Network Support** — Use Wi-Fi, mobile data and Ethernet together.
- **Intelligent Load Balancing** — Distribute connections based on network conditions.
- **Automatic Failover** — Handle unavailable network paths and retry through alternatives.
- **Live Network Monitoring** — Track interface availability and connectivity.
- **Real-Time Statistics** — Monitor upload, download and individual interface activity.
- **Bandwidth Limits** — Configure speed limits for individual networks.
- **Automatic Pause** — Automatically pause under configured conditions.
- **Quick Settings Tile** — Control Netuner directly from Android Quick Settings.
- **Boot Integration** — Support for starting after device reboot.
- **Native Rust Engine** — Networking and forwarding logic implemented in Rust.

## How it works

Netuner uses Android's `VpnService` to capture application traffic and a native Rust engine to handle network forwarding.

The engine uses Android network handles to bind outgoing sockets to their respective network connections.

This allows connections to be distributed across available interfaces while maintaining individual network monitoring and statistics.

## Requirements

- Android 8.0 or later.
- ARM64 or ARMv7 device.
- Permission to establish an Android VPN connection.

## Getting started

1. Download the latest APK from [Releases](https://github.com/rishabhnjadhav/netuner-android/releases).
2. Install and open Netuner.
3. Grant the VPN permission when prompted.
4. Start Netuner and monitor your available connections.

## Technology

- Kotlin
- Jetpack Compose
- Android VPNService
- Rust
- Tokio
- JNI
- Android Network APIs

## Desktop version

Netuner is also available for desktop platforms.

→ [Netuner Desktop](https://github.com/rishabhnjadhav/netuner)

## License

MIT License. See [LICENSE](LICENSE).
