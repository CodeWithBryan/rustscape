// A copy of oracle/quest-kit/stand-ins/core/ServerConstants.kt (a port has one overlay folder): keep the two alike.
// The quest kit's ServerConstants: SERVER_NAME is a real static field here (`@JvmField`, as the original's), because
// Java quest content (PikkupstixDialogue) reads it as a field; its value is the kit's default world name, "2009scape"
// (the content kit's getter reads the case's "serverName", which no quest kit case sets; the recording host answers
// "2009scape" without it). SECOND_BANK stays the field the harness sets. A field read is not recorded.
package core

class ServerConstants {
    companion object {
        @JvmField
        var SECOND_BANK = false

        @JvmField
        var SERVER_NAME: String = "2009scape"
    }
}
