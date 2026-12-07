// Recording stand-in for SceneryDefinition (WizardTowerPlugin.newInstance): forId recorded as "sceneryDef", one
// definition per id and world holding the handler map option handlers write (each put recorded as
// "sceneryHandlerPut"), and getOptionHandler(id, option), recorded as "sceneryOptionHandler" and answering null (no
// case registers a scenery handler of another class). Not a port of SceneryDefinition.
package core.cache.def.impl;
import oracle.Rec;import java.util.*;
public class SceneryDefinition {
 public static Map<Integer,SceneryDefinition> all=new TreeMap<>();public static Object allWorld;
 private final int id;public final Map<String,Object> handlerMap;
 private SceneryDefinition(int id){this.id=id;
  handlerMap=new HashMap<String,Object>(){@Override public Object put(String k,Object v){Rec.emit("sceneryHandlerPut",id,k,oracle.Describe.value(v));return super.put(k,v);}};}
 public static SceneryDefinition forId(int id){Rec.emit("sceneryDef",id);
  if(allWorld!=oracle.Oracle.worldObject()){all=new TreeMap<>();allWorld=oracle.Oracle.worldObject();}return all.computeIfAbsent(id,SceneryDefinition::new);}
 public Map<String,Object> getHandlers(){return handlerMap;}
 public static core.game.interaction.OptionHandler getOptionHandler(int id,String option){Rec.emit("sceneryOptionHandler",id,option);return null;}
}
