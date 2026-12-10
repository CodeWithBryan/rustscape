package core

import oracle.W
import org.json.simple.JSONObject

/** Adapter: each archive is the case's declared one; reads and writes of a key are recorded. getInt and getBoolean are spliced. */
class ServerStore {
    class Archive(val name: String) : JSONObject() {
        override fun get(key: Any?): Any? {
            W.emit("storeGet", name, key)
            val archive = (W.state["store"] as JSONObject)[name] as JSONObject? ?: return null
            return archive[key]
        }
        @Suppress("UNCHECKED_CAST")
        override fun put(key: Any?, value: Any?): Any? {
            W.emit("storePut", name, key, value)
            val stores = W.state["store"] as JSONObject
            val archive = stores.getOrPut(name) { JSONObject() } as JSONObject
            return archive.put(key, value)
        }
    }

    companion object {
        @JvmStatic
        fun getArchive(name: String): JSONObject = Archive(name)

        /* GET_INT */

        /* GET_BOOLEAN */
    }
}
