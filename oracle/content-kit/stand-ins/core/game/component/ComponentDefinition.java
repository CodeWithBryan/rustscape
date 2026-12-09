// Recording stand-in for ComponentDefinition.forId(id).setPlugin(plugin) (a ComponentPlugin registering itself from
// its newInstance), recorded as "componentPlugin" with the id and the plugin's class name; the plugin is kept per id
// (a new case world starts with none) for the kit's "component" action (ops/component.java). Not a port of
// ComponentDefinition (no cache definitions).
package core.game.component;
import oracle.Rec;import java.util.*;
public class ComponentDefinition {
 private static Map<Integer,ComponentDefinition> all=new TreeMap<>();private static Object allWorld;
 public final int id;public ComponentPlugin plugin;
 private ComponentDefinition(int id){this.id=id;}
 /** The definition of id in this case's world, unrecorded (the original's forId reads its map). */
 public static ComponentDefinition forId(int id){if(allWorld!=oracle.Oracle.worldObject()){all=new TreeMap<>();allWorld=oracle.Oracle.worldObject();}return all.computeIfAbsent(id,ComponentDefinition::new);}
 public ComponentPlugin getPlugin(){return plugin;}
 public void setPlugin(ComponentPlugin plugin){Rec.emit("componentPlugin",id,plugin==null?null:plugin.getClass().getName());this.plugin=plugin;}
}
