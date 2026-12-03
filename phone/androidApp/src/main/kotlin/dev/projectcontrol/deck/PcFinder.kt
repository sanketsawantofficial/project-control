// Finds this phone's PC on the home network when its address has changed: the PC
// announces _ctrldeck._tcp with its fingerprint (pc/link/src/announce.rs), and only the
// PC with this phone's fingerprint counts. Gives up after a few seconds.
package dev.projectcontrol.deck

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.Handler
import android.os.Looper

class PcFinder(context: Context) {
    private val nsd = context.getSystemService(Context.NSD_SERVICE) as NsdManager
    private val main = Handler(Looper.getMainLooper())

    /** Look for the PC with `fingerprint`; `found` gets its address and port, or null. */
    fun find(fingerprint: String, found: (Pair<String, Int>?) -> Unit) {
        var done = false
        lateinit var listener: NsdManager.DiscoveryListener
        fun finish(result: Pair<String, Int>?) {
            if (done) return
            done = true
            runCatching { nsd.stopServiceDiscovery(listener) }
            main.post { found(result) }
        }
        listener = object : NsdManager.DiscoveryListener {
            override fun onDiscoveryStarted(serviceType: String) {}
            override fun onDiscoveryStopped(serviceType: String) {}
            override fun onStartDiscoveryFailed(serviceType: String, errorCode: Int) = finish(null)
            override fun onStopDiscoveryFailed(serviceType: String, errorCode: Int) {}
            override fun onServiceLost(service: NsdServiceInfo) {}

            override fun onServiceFound(service: NsdServiceInfo) {
                // One resolve at a time is all older Android allows; a busy one is skipped
                nsd.resolveService(service, object : NsdManager.ResolveListener {
                    override fun onResolveFailed(info: NsdServiceInfo, errorCode: Int) {}

                    override fun onServiceResolved(info: NsdServiceInfo) {
                        val print = info.attributes["f"]?.decodeToString()
                        val host = info.host?.hostAddress
                        if (print == fingerprint && host != null) finish(host to info.port)
                    }
                })
            }
        }
        runCatching { nsd.discoverServices("_ctrldeck._tcp", NsdManager.PROTOCOL_DNS_SD, listener) }
            .onFailure { finish(null) }
        main.postDelayed({ finish(null) }, 6000)
    }
}
