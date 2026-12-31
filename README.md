# Netuner

<p align="center">
  <img src="https://raw.githubusercontent.com/rishabhnjadhav/netuner/master/assets/netuner.svg" width="180" alt="Netuner" />
</p>

<h3 align="center">One connection is good. Multiple are better.</h3>

<p align="center">
  Combine multiple network interfaces into one intelligent connection experience.
</p>

<p align="center">
  <a href="https://github.com/rishabhnjadhav/netuner-android/releases">Releases</a> ·
  <a href="https://github.com/rishabhnjadhav/netuner-android/issues">Issues</a> ·
  <a href="https://github.com/rishabhnjadhav/netuner">Desktop Version</a>
</p>

---

## What is Netuner?

Netuner brings multiple network connections together.

Use Wi-Fi, mobile data, and Ethernet as one coordinated connection instead of relying on a single network. Netuner manages available interfaces, distributes traffic, and helps maintain connectivity when a network becomes unavailable.

No external VPN server. No cloud account. Just your networks, working together.

## Features

- **Multi-network support** — Wi-Fi, cellular, and Ethernet.
- **Traffic distribution** — Forward traffic across available network interfaces.
- **Automatic failover** — Adapt when a network becomes unavailable.
- **Live monitoring** — Track network activity and connection statistics.
- **Per-network controls** — Configure bandwidth limits for individual interfaces.
- **Quick Settings tile** — Control Netuner directly from Android's notification shade.
- **Automatic pause** — Pause when the required network conditions aren't met.
- **Boot integration** — Option to resume operation after restarting your device.

## How it works

Netuner uses Android's `VpnService` to create a local VPN interface and capture device traffic.

The native Rust networking engine handles packet forwarding and network selection. Kotlin manages the Android service and application interface, with JNI connecting the two layers.

```text
       Android Applications
                │
                ▼
       Android VpnService
                │
                ▼
        Native Rust Engine
                │
        ┌───────┼────────┐
        ▼       ▼        ▼
      Wi-Fi  Cellular  Ethernet
        │       │        │
        └───────┼────────┘
                ▼
             Internet
```

## Requirements

- Android device
- Android 8.0 (API 26) or later
- Network connections you want to use
- VPN permission granted to Netuner

Root access is not required.

## Getting started

1. Download the latest APK from [Releases](https://github.com/rishabhnjadhav/netuner-android/releases).
2. Install Netuner on your Android device.
3. Open the app and grant the requested VPN permission.
4. Enable the available network interfaces.
5. Start Netuner and monitor your connection.

## Technology

- **Kotlin** — Android application and service.
- **Rust** — Native networking engine.
- **JNI** — Kotlin and Rust integration.
- **Android VpnService** — Local traffic interception.
- **Android Connectivity APIs** — Network discovery and monitoring.

## Desktop version

Netuner is also available on desktop.

[Explore Netuner for Desktop](https://github.com/rishabhnjadhav/netuner)

## License

See the [LICENSE](https://github.com/rishabhnjadhav/netuner-android/blob/master/LICENSE) file for details.
