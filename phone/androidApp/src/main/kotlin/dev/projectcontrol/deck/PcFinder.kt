// Finds this phone's PC on the home network when its address has changed: the PC
// announces _ctrldeck._tcp with its fingerprint (pc/link/src/announce.rs), and only the
// PC with this phone's fingerprint counts. Gives up after a few seconds.
package dev.projectcontrol.deck

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.Handler
import android.os.Looper

/** A PC on the home network, as it announces itself. */
data class FoundPc(val name: String, val fingerprint: String, val host: String, val port: Int)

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

    /** Every PC found in about 4 seconds, for pairing without the camera. */
    fun list(found: (List<FoundPc>) -> Unit) {
        val pcs = linkedMapOf<String, FoundPc>()
        val queue = ArrayDeque<NsdServiceInfo>()
        var resolving = false
        lateinit var listener: NsdManager.DiscoveryListener
        fun next() {
            if (resolving) return
            val service = queue.removeFirstOrNull() ?: return
            resolving = true
            nsd.resolveService(service, object : NsdManager.ResolveListener {
                override fun onResolveFailed(info: NsdServiceInfo, errorCode: Int) {
                    main.post { resolving = false; next() }
                }

                override fun onServiceResolved(info: NsdServiceInfo) {
                    val print = info.attributes["f"]?.decodeToString()
                    val host = info.host?.hostAddress
                    main.post {
                        if (print != null && host != null) {
                            val name = info.attributes["n"]?.decodeToString() ?: info.serviceName
                            pcs[print] = FoundPc(name, print, host, info.port)
                        }
                        resolving = false
                        next()
                    }
                }
            })
        }
        listener = object : NsdManager.DiscoveryListener {
            override fun onDiscoveryStarted(serviceType: String) {}
            override fun onDiscoveryStopped(serviceType: String) {}
            override fun onStartDiscoveryFailed(serviceType: String, errorCode: Int) {}
            override fun onStopDiscoveryFailed(serviceType: String, errorCode: Int) {}
            override fun onServiceLost(service: NsdServiceInfo) {}
            override fun onServiceFound(service: NsdServiceInfo) {
                main.post { queue.addLast(service); next() }
            }
        }
        runCatching { nsd.discoverServices("_ctrldeck._tcp", NsdManager.PROTOCOL_DNS_SD, listener) }
        main.postDelayed({
            runCatching { nsd.stopServiceDiscovery(listener) }
            found(pcs.values.toList())
        }, 4000)
    }
}
