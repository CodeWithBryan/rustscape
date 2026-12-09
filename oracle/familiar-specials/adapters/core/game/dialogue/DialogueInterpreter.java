package core.game.dialogue;
import oracle.W;
// DialogueInterpreter.contains(id) (CompostMoundNPC.configureFamiliar): recorded; true when the case sets "dialogueRegistered".
public final class DialogueInterpreter {
    public static boolean contains(int id) { W.emit("dialogue_contains", id); return W.flag("dialogueRegistered"); }
}
