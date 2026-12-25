package core.plugin
import oracle.W
/** Adapter: definePlugins, each plugin's class recorded (the driver defines the classes it drives itself). */
object ClassScanner {
    @JvmStatic
    fun definePlugins(vararg plugins: Plugin<*>) {
        for (p in plugins) W.emit("definePlugin", p.javaClass.simpleName)
    }
}
