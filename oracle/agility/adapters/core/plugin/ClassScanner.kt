package core.plugin
// definePlugin is recorded.
object ClassScanner {
    @JvmStatic
    fun definePlugin(plugin: Plugin<*>) { oracle.W.emit("define_plugin", plugin.javaClass.name) }
}
