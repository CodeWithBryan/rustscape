package core.game.node.entity.player;

import core.game.component.Component;
import core.game.container.Container;
import core.game.dialogue.DialogueInterpreter;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
import org.json.simple.JSONObject;

/** Adapter: a player of the case ("players": name, inventory). Each member records its call. Not a port. */
public class Player extends core.game.node.entity.Entity {
    public final String name;
    public final Map<Integer, Integer> held = new HashMap<>();
    private final Container inventory = new Container(this);
    private final DialogueInterpreter interpreter = new DialogueInterpreter(this);
    private final InterfaceManager interfaces = new InterfaceManager();
    private final PulseManager pulses = new PulseManager();
    /** The pulse the pulse manager runs. */
    public Pulse pulse;

    @SuppressWarnings("unchecked")
    public Player(JSONObject s) {
        name = (String) s.get("name");
        location = new Location(1675, 5599, 0);
        JSONObject inv = (JSONObject) s.get("inventory");
        if (inv != null) for (Object e : inv.entrySet()) {
            Map.Entry<String, Object> v = (Map.Entry<String, Object>) e;
            held.put(Integer.parseInt(v.getKey()), ((Number) v.getValue()).intValue());
        }
    }
    @Override public int getId() { return 0; }
    public Container getInventory() { return inventory; }
    public DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public InterfaceManager getInterfaceManager() { return interfaces; }
    public PulseManager getPulseManager() { return pulses; }
    public void sendMessage(String message) { W.emit("message", name, message); }
    public void faceLocation(Location l) { W.emit("faceLocation", name, W.loc(l)); }

    public final class InterfaceManager {
        public Component open(Component component) {
            W.emit("openInterface", name, component.getId());
            return component;
        }
    }
    public final class PulseManager {
        public void run(Pulse p) {
            W.emit("pulseRun", name, p.getClass().getSimpleName());
            pulse = p;
        }
    }
}
