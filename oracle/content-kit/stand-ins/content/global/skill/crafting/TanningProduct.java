// Recording stand-in for TanningProduct (content/global/skill/crafting/TanningProduct.java), for the tanners'
// dialogues: the original enum's constants and their (button, item, product) table, copied unchanged, so values()
// and getItem() answer as the original; open(player, npc) is recorded as "TanningProduct.open" with the player's oid
// and the NPC id. Not a port of open: the tanning interface (324) and its listener are world::crafting_tanning's
// (fixtures/crafting-armour), not modelled here.
package content.global.skill.crafting;
import oracle.Rec;import core.game.node.entity.player.Player;
public enum TanningProduct {
 SOFT_LEATHER(1, 1739, 1741),
 HARD_LEATHER(2, 1739, 1743),
 SNAKESKIN(3, 6287, 6289),
 SNAKESKIN2(4, 7801, 6289),
 GREEN_DHIDE(5, 1753, 1745),
 BLUEDHIDE(6, 1751, 2505),
 REDDHIDE(7, 1749, 2507),
 BLACKDHIDE(8, 1747, 2509);
 private final int button;private final int item;private final int product;
 TanningProduct(int button,int item,int product){this.button=button;this.item=item;this.product=product;}
 public int getButton(){return button;}
 public int getItem(){return item;}
 public int getProduct(){return product;}
 public static void open(final Player player,final int npc){Rec.emit("TanningProduct.open",player==null?null:player.oid,npc);}
}
