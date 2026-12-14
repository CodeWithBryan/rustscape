// Stand-in: the two MageTrainingArenaPlugin constants the arena's dialogues read (docs/mta-dialogues.md): the
// progress hat (an Item built by the class initialiser, not recorded) and the shop (MTAShop's stand-in). The
// plugin itself (its handlers, zones and shop) is world::mta, checked by oracle/mta.
package content.minigame.mta;
import core.game.node.item.Item;
public final class MageTrainingArenaPlugin {
 public static final Item PROGRESS_HAT = new Item(6885);
 public static final MTAShop SHOP = new MTAShop();
}
