package core.game.node.scenery;
import java.util.ArrayList;
import java.util.List;
import oracle.W;
/**
 * Adapter: a landscape of the objects added. remove takes a present object
 * out and makes it inactive (false when absent, as LandscapeParser.removeScenery's
 * null); replace removes, then adds.
 */
public final class SceneryBuilder {
    private static final List<Scenery> landscape = new ArrayList<>();
    public static Scenery add(Scenery object) {
        W.emit("sceneryAdd", object.serial);
        landscape.add(object);
        return object;
    }
    public static boolean remove(Scenery object) {
        boolean present = landscape.remove(object);
        if (present) object.setActive(false);
        W.emit("sceneryRemove", object.serial, present);
        return present;
    }
    public static boolean replace(Scenery remove, Scenery construct) {
        boolean present = landscape.remove(remove);
        if (present) {
            remove.setActive(false);
            landscape.add(construct);
        }
        W.emit("sceneryReplace", remove.serial, construct.serial, present);
        return present;
    }
}
