package netuner

interface OwnerResolver {
    fun ownerUid(proto: Long, srcIP: String, srcPort: Long, dstIP: String, dstPort: Long): Long
}

/** The Rust engine (android/rust). */
object Netuner {
    init { System.loadLibrary("netuner_android") }
    external fun setNetworks(json: String)
    external fun startMonitor()
    external fun start(fd: Long, mtu: Long)
    external fun pause()
    external fun stop()
    external fun stats(): String
    external fun setAutoWeights(on: Boolean)
    external fun setIPv6Mode(mode: String)
    external fun setLimit(name: String, mbps: Double)
    external fun setLimitsJSON(json: String?)
    external fun limitsJSON(): String
    external fun parseLimit(text: String): Double
    external fun newer(current: String, tag: String): Boolean
    external fun autoSetEnabled(enabled: Boolean, on: Boolean)
    external fun autoStart()
    external fun autoUserSet(on: Boolean)
    external fun autoTick(on: Boolean): Int
    fun setOwnerResolver(r: OwnerResolver?) {} // per-app grouping is not ported yet
}
