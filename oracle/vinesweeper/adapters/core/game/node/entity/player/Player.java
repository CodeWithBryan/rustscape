package core.game.node.entity.player;

import core.game.component.Component;
import core.game.node.entity.Entity;
import core.game.node.entity.skill.Skills;
import oracle.Inv;
import oracle.W;

/** Adapter: a declared player; its managers record. */
public class Player extends Entity {
    public Player(String name) {
        super(name, -1, null);
    }

    public String getName() {
        return name;
    }

    public Inv getInventory() {
        return new Inv(name);
    }

    public Skills getSkills() {
        return new Skills(name);
    }

    public void sendMessage(String text) {
        W.emit("message", name, text);
    }

    public InterfaceManager getInterfaceManager() {
        return new InterfaceManager();
    }

    public PacketDispatch getPacketDispatch() {
        return new PacketDispatch();
    }

    public SavedData getSavedData() {
        return new SavedData();
    }

    public DialogueInterpreter getDialogueInterpreter() {
        return new DialogueInterpreter();
    }

    public final class InterfaceManager {
        public void open(Component c) {
            W.emit("openInterface", name, c.getId());
        }

        public void closeOverlay() {
            W.emit("closeOverlay", name);
        }
    }

    public final class PacketDispatch {
        public void sendInterfaceConfig(int iface, int child, boolean hidden) {
            W.emit("interfaceConfig", name, iface, child, hidden);
        }
    }

    public final class SavedData {
        public GlobalData getGlobalData() {
            return new GlobalData();
        }
    }

    public final class GlobalData {
        public int getEssenceTeleporter() {
            return -1;
        }

        public void setEssenceTeleporter(int id) {
            W.emit("essenceTeleporter", name, id);
        }
    }

    public final class DialogueInterpreter {
        public void sendInput(boolean string, String prompt) {
            W.emit("sendInput", name, string, prompt);
        }
    }
}
