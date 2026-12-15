package core

import org.json.simple.JSONObject
import oracle.W

/** Adapter: ServerStore.getArchive (the case's recording "daily-jobs-tracking" archive) and getInt's body. Not a port. */
class ServerStore {
    companion object {
        @JvmStatic
        fun getArchive(name: String): JSONObject {
            if (name != "daily-jobs-tracking") throw IllegalStateException("archive $name")
            return W.store
        }

        @JvmStatic
        fun JSONObject.getInt(key: String, default: Int = 0): Int {
            return when(val value = this[key]){
                is Long -> value.toInt()
                is Double -> value.toInt()
                is Float -> value.toInt()
                is Int -> value
                else -> default
            }
        }
    }
}
