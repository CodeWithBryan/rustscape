// Replaces the dialogue-dsl ServerConstants stand-in (Adapters.kt): SECOND_BANK stays the field the harness sets, and
// SERVER_NAME, a static field of the original (`@JvmField var`, set from the configuration), reads the case world's
// "serverName" (absent: "2009scape", the kit's default world name). A field read is not a call: it is not recorded,
// as the original's getstatic cannot fail; the native side answers it with content::Services::server_name.
package core

class ServerConstants {
    companion object {
        @JvmField
        var SECOND_BANK = false

        @JvmStatic
        val SERVER_NAME: String
            get() = oracle.Oracle.worldText("serverName", "2009scape")
    }
}
