package core.api

import core.tools.Log

/** Adapter: ContentAPI.log records its origin's simple name, level and message. Not a port. */
fun log(origin: Class<*>, type: Log, message: String) {
    oracle.W.emit("log", origin.simpleName, type.name, message)
}
