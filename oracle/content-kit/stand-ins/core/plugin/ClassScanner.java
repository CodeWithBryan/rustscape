// Recording stand-in for ClassScanner.definePlugin(plugin) (a plugin registering others from its newInstance),
// recorded as "definePlugin" with the plugin's class name. The registration itself is not modelled.
package core.plugin;
import oracle.Rec;
public final class ClassScanner {
 public static void definePlugin(Plugin<?> plugin){Rec.emit("definePlugin",plugin==null?null:plugin.getClass().getName());}
}
