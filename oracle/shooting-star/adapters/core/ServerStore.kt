package core

import oracle.W
import org.json.simple.JSONObject

/**
 * Adapter: the archives are the case's declared `store` (archive -> object);
 * every write to one is recorded with its archive. getInt, getString and
 * getBoolean are spliced verbatim from the pinned source.
 */
class ServerStore {
    class Archive(val name: String, from: Map<*, *>?) : JSONObject() {
        init { if (from != null) for ((k, v) in from) super.put(k, v) }
        override fun put(key: Any?, value: Any?): Any? {
            W.emit("store", name, key, value)
            return super.put(key, value)
        }
    }

    companion object {
        val fileMap = HashMap<String, JSONObject>()

        @JvmStatic
        fun getArchive(name: String): JSONObject {
            if (fileMap[name] == null) {
                fileMap[name] = Archive(name, W.`object`("store")[name] as Map<*, *>?)
            }
            return fileMap[name]!!
        }

        @JvmStatic
        /* GET_INT */

        @JvmStatic
        /* GET_STRING */

        @JvmStatic
        /* GET_BOOLEAN */
    }
}
