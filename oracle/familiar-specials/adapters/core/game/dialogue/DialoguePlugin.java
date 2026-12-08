package core.game.dialogue;
import oracle.W;
public class DialoguePlugin {
    public boolean handle(int interfaceId, int buttonId) { W.emit("dialogue_handle", interfaceId, buttonId); return true; }
}
