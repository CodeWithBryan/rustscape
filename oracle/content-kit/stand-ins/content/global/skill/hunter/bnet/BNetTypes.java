// Stand-in for BNetTypes.getImplings(): the ten ImplingNodes of the original enum in its order (baby to dragon),
// each with its jar (11238 to 11256, the original's rewards). Unrecorded, as the original's static getter is.
// Not a port of BNetTypes (the butterflies and the catching are world::hunter's, checked by hunter-oracle).
package content.global.skill.hunter.bnet;
import core.game.node.item.Item;import java.util.*;
public class BNetTypes {
 private static final List<ImplingNode> IMPLINGS=new ArrayList<>(20);
 static{for(int jar=11238;jar<=11256;jar+=2)IMPLINGS.add(new ImplingNode(new Item(jar)));}
 public static List<ImplingNode> getImplings(){return IMPLINGS;}
}
