// The quest kit's NPCDefinition: the content kit's (below, unchanged) plus setName(name), recorded as "npcDefSetName"
// with the id and the name, which getName answers afterwards (DrezelDialogue names Drezel's definition).
// The content kit's: replaces the dialogue-dsl NPCDefinition stand-in for content ports: forId and getName as there ("npcDef", the name
// "Npc <id>"), plus one definition per id and world holding the handler map option handler plugins write
// (NPCDefinition.getHandlers().put("option:...", handler)), each put recorded as "npcHandlerPut".
package core.cache.def.impl;
import oracle.Rec;import java.util.*;
public class NPCDefinition {
 public static Map<Integer,NPCDefinition> all=new TreeMap<>();public static Object allWorld;
 private final int id;private String name;public final Map<String,Object> handlerMap;
 private NPCDefinition(int id){this.id=id;name="Npc "+id;
  handlerMap=new HashMap<String,Object>(){@Override public Object put(String k,Object v){Rec.emit("npcHandlerPut",id,k,oracle.Describe.value(v));return super.put(k,v);}};}
 /** The definition of id in this case's world (a new world starts with none). */
 public static NPCDefinition raw(int id){if(allWorld!=oracle.Oracle.worldObject()){all=new TreeMap<>();allWorld=oracle.Oracle.worldObject();}return all.computeIfAbsent(id,NPCDefinition::new);}
 public static NPCDefinition forId(int id){Rec.emit("npcDef",id);return raw(id);}
 public String getName(){return name;}
 public void setName(String name){Rec.emit("npcDefSetName",id,name);this.name=name;}
 public Map<String,Object> getHandlers(){return handlerMap;}
}
