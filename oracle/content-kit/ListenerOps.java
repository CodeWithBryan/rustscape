// Harness actions oracle/content-kit/listener.py splices into the dialogue-dsl Oracle.act (before its default branch,
// after the dialogue kit's own actions), and the harness class oracle.Listen it adds. Not compiled on its own.
//
// define   (class)                        ClassScanner's InteractionListener branch: the no-argument constructor, then
//                                         defineListeners() and defineDestinationOverrides()
// interact (type, id, option, node)       the handler InteractionListeners.get(id, type, option) ?: get(option, type)
//                                         finds, invoked with (player, node): what the listener's arrival does; "none"
//                                         when nothing is registered
// use      (type, used, with, usedId, withId)   the handler get(usedId, withId, type) finds (for ITEM, the flipped
//                                         lookup next, as InteractionListeners.run does), invoked with (player, used,
//                                         with) in the order it was found; "none" when nothing is registered
// equip    (id, node, equip)              the equip or unequip handler of the id; "none" when nothing is registered
// dest     (type, id, option, node)       the destination override getOverride(type, id, option) ?: (type, id) ?:
//                                         (type, option) finds, invoked with (player, node): [x, y, z]; "none"
//
// A node is ["npc", i] (the case's NPC i), ["scenery", i] (the case world's "scenery" entry i: [id, x, y, z]),
// ["item", i] (Item.all's i) or ["player"]. The lookups are the harness's, not recorded: the registry's own lookups
// and run paths are ported and checked by interaction-listeners-oracle.
//// actions
   case"define":{Object l=Class.forName((String)a.get("class")).getDeclaredConstructor().newInstance();((core.game.interaction.InteractionListener)l).defineListeners();((core.game.interaction.InteractionListener)l).defineDestinationOverrides();return null;}
   case"interact":{kotlin.jvm.functions.Function2 h=Listen.on(Rec.n(a.get("type")),Rec.n(a.get("id")),(String)a.get("option"));if(h==null)return "none";return h.invoke(player,Listen.node((List)a.get("node")));}
   case"use":{int t=Rec.n(a.get("type")),u=Rec.n(a.get("usedId")),w=Rec.n(a.get("withId"));Object used=Listen.node((List)a.get("used")),with=Listen.node((List)a.get("with"));
    kotlin.jvm.functions.Function3 h=Listen.use(u,w,t);if(h==null&&t==0){h=Listen.use(w,u,t);Object s=used;used=with;with=s;}if(h==null)return "none";return h.invoke(player,used,with);}
   case"equip":{kotlin.jvm.functions.Function2 h=Listen.equip(Rec.n(a.get("id")),Boolean.TRUE.equals(a.get("equip")));if(h==null)return "none";return h.invoke(player,Listen.node((List)a.get("node")));}
   case"dest":{kotlin.jvm.functions.Function2 h=Listen.dest(Rec.n(a.get("type")),Rec.n(a.get("id")),(String)a.get("option"));if(h==null)return "none";core.game.world.map.Location l=(core.game.world.map.Location)h.invoke(player,Listen.node((List)a.get("node")));return l==null?null:Arrays.asList(l.x,l.y,l.z);}
//// helpers
//// oracle/Listen.java
package oracle;
import java.util.*;
import kotlin.jvm.functions.*;
import core.game.node.Node;
/** The listener kit's harness registry: the handlers the recording InteractionListeners stores, by the original's
 * keys, and the per-case nodes. Rebuilt when the case world changes. */
public final class Listen {
 static Object world;static Map<String,Object> on,use,dest;static Map<Object,String> labels;static List<core.game.node.scenery.Scenery> scenery;
 static void state(){if(world==Oracle.world)return;world=Oracle.world;on=new HashMap<>();use=new HashMap<>();dest=new HashMap<>();labels=new IdentityHashMap<>();
  scenery=new ArrayList<>();for(Object o:(List)Oracle.world.getOrDefault("scenery",Collections.emptyList())){List s=(List)o;scenery.add(new core.game.node.scenery.Scenery(scenery.size(),Rec.n(s.get(0)),Rec.n(s.get(1)),Rec.n(s.get(2)),Rec.n(s.get(3))));}}
 /** A handler's label: "L<n>", n the order of the function object's first registration. */
 public static String label(Object f){state();String l=labels.get(f);if(l==null){l="L"+labels.size();labels.put(f,l);}return l;}
 /** The original's lowercasing (String.toLowerCase(), the default locale: en-US for the oracle). */
 public static String lower(String s){return s.toLowerCase();}
 public static void on(String key,Object f){state();on.put(key,f);}
 public static void use(String key,Object f){state();use.put(key,f);}
 public static void dest(String key,Object f){state();dest.put(key,f);}
 static Function2 on(int type,int id,String option){state();Object f=on.get(id+":"+type+":"+lower(option));if(f==null)f=on.get(type+":"+lower(option));return (Function2)f;}
 static Function3 use(int used,int with,int type){state();Object f=use.get(used+":"+with+":"+type);if(f==null)f=use.get(with+":"+type);return (Function3)f;}
 static Function2 equip(int id,boolean equip){state();return (Function2)on.get((equip?"equip:":"unequip:")+id);}
 static Function2 dest(int type,int id,String option){state();Object f=dest.get(type+":"+id+":"+lower(option));if(f==null)f=dest.get(type+":"+id);if(f==null)f=dest.get(type+":"+option);return (Function2)f;}
 /** A case node: ["npc", i], ["scenery", i], ["item", i] or ["player"]. */
 static Node node(List spec){state();String k=(String)spec.get(0);
  switch(k){case"npc":return Oracle.npcs.get(Rec.n(spec.get(1)));case"scenery":return scenery.get(Rec.n(spec.get(1)));
   case"item":return core.game.node.item.Item.all.get(Rec.n(spec.get(1)));case"player":return Oracle.player;default:throw new AssertionError(spec);}}
}
