package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.plugin.Plugin;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: the allowed nodes, addHandler (recorded, the handler kept by "id:type" for the driver) and the null getDestination. */
public abstract class UseWithHandler implements Plugin<Object> {
    public static final int ITEM_TYPE = 0;
    public static final int NPC_TYPE = 1;
    public static final int OBJECT_TYPE = 2;
    private final int[] allowedNodes;
    public UseWithHandler(int... allowedNodes) { this.allowedNodes = allowedNodes; }
    @SuppressWarnings("unchecked")
    public static void addHandler(int id, int type, UseWithHandler handler) {
        JSONArray a = new JSONArray();
        for (int n : handler.allowedNodes) a.add(n);
        W.emit("useHandler", id, type, handler.getClass().getSimpleName(), a);
        W.options.put("use:" + id + ":" + type, handler);
    }
    public abstract boolean handle(NodeUsageEvent event);
    public Location getDestination(Player player, Node with) { return null; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
