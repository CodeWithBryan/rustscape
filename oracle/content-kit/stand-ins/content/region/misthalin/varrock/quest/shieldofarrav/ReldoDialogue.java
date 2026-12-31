// Stand-in for ReldoDialogue, one of the plugins ShieldofArrav.newInstance defines (ClassScanner.definePlugins records
// its class name); its own corpus is reldo-dialogue. Compile-only here.
package content.region.misthalin.varrock.quest.shieldofarrav;
public class ReldoDialogue implements core.plugin.Plugin<Object> {
 public core.plugin.Plugin<Object> newInstance(Object arg){throw new IllegalStateException("ReldoDialogue is not compiled here");}
 public Object fireEvent(String identifier,Object... args){throw new IllegalStateException("ReldoDialogue is not compiled here");}
}
