// The quest kit's ClassScanner: the content kit's stand-in (definePlugin(plugin), a plugin registering others from
// its newInstance, recorded as "definePlugin" with the plugin's class name; the registration itself is not
// modelled) plus definePlugins, the original body (DragonSlayer's newInstance).
package core.plugin;
import oracle.Rec;
public final class ClassScanner {
 // definePlugins: the original body (definePlugin of each in turn).
 public static void definePlugins(Plugin<?>... plugins){int pluginsLength=plugins.length;for(int i=0;i<pluginsLength;i++){Plugin<?> p=plugins[i];definePlugin(p);}}
 public static void definePlugin(Plugin<?> plugin){Rec.emit("definePlugin",plugin==null?null:plugin.getClass().getName());}
}
