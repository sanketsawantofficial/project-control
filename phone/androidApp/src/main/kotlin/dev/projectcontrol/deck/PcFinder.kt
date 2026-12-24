// Finds this phone's PC on the home network when its address has changed: the PC
// announces _ctrldeck._tcp with its fingerprint (pc/link/src/announce.rs), and only the
// PC with this phone's fingerprint counts. Gives up after a few seconds.
package dev.projectcontrol.deck

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.Build
import android.os.Handler
import android.os.Looper
import dev.projectcontrol.deck.link.homeAddress

/** A PC on the home network, as it announces itself. On a cable and on Wi-Fi at once it has
 *  two addresses, and only one may answer this phone. */
data class FoundPc(val name: String, val fingerprint: String, val hosts: List<String>, val port: Int)

class PcFinder(context: Context) {
    private val nsd = context.getSystemService(Context.NSD_SERVICE) as NsdManager
    private val main = Handler(Looper.getMainLooper())

    /** Look for the PC with `fingerprint`; `found` gets its addresses and port, or null. */
    fun find(fingerprint: String, found: (Pair<List<String>, Int>?) -> Unit) {
        var mine: FoundPc? = null
        look(6000, { pc -> (pc.fingerprint == fingerprint).also { if (it) mine = pc } }) { found(mine?.let { it.hosts to it.port }) }
    }

    /** Every PC found in about 4 seconds, for pairing without the camera. */
    fun list(found: (List<FoundPc>) -> Unit) {
        val pcs = linkedMapOf<String, FoundPc>()
        look(4000, { pc -> pcs[pc.fingerprint] = pc; false }) { found(pcs.values.toList()) }
    }

    /** Look for at most `ms`. Each PC goes to `each`, which says true to stop there; `done`
     *  comes once, last. Everything is on the main thread. */
    private fun look(ms: Long, each: (FoundPc) -> Boolean, done: () -> Unit) {
        val queue = ArrayDeque<NsdServiceInfo>()
        var resolving = false
        var over = false
        lateinit var listener: NsdManager.DiscoveryListener
        fun finish() {
            if (over) return
            over = true
            runCatching { nsd.stopServiceDiscovery(listener) }
            done()
        }
        // One at a time: older Android refuses a second while one is under way
        fun next() {
            if (resolving || over) return
            val service = queue.removeFirstOrNull() ?: return
            resolving = true
            nsd.resolveService(service, object : NsdManager.ResolveListener {
                override fun onResolveFailed(info: NsdServiceInfo, errorCode: Int) {
                    main.post { resolving = false; next() }
                }

                override fun onServiceResolved(info: NsdServiceInfo) {
                    val print = info.attributes["f"]?.decodeToString()
                    val hosts = addressesOf(info)
                    main.post {
                        resolving = false
                        if (!over && print != null && hosts.isNotEmpty()) {
                            val name = info.attributes["n"]?.decodeToString() ?: info.serviceName
                            if (each(FoundPc(name, print, hosts, info.port))) return@post finish()
                        }
                        next()
                    }
                }
            })
        }
        listener = object : NsdManager.DiscoveryListener {
            override fun onDiscoveryStarted(serviceType: String) {}
            override fun onDiscoveryStopped(serviceType: String) {}
            override fun onStartDiscoveryFailed(serviceType: String, errorCode: Int) { main.post { finish() } }
            override fun onStopDiscoveryFailed(serviceType: String, errorCode: Int) {}
            override fun onServiceLost(service: NsdServiceInfo) {}
            override fun onServiceFound(service: NsdServiceInfo) {
                main.post { queue.addLast(service); next() }
            }
        }
        runCatching { nsd.discoverServices("_ctrldeck._tcp", NsdManager.PROTOCOL_DNS_SD, listener) }
            .onFailure { main.post { finish() } }
        main.postDelayed({ finish() }, ms)
    }

    @Suppress("DEPRECATION")
    private fun addressesOf(info: NsdServiceInfo): List<String> {
        val all = if (Build.VERSION.SDK_INT >= 34) info.hostAddresses else listOfNotNull(info.host)
        return all.mapNotNull { homeAddress(it.hostAddress) }
    }
}
