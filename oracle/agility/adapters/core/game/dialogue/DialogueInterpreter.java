package core.game.dialogue;
// open and sendDialogue are recorded.
public class DialogueInterpreter {
    public boolean open(int id, Object... args) { oracle.W.emit("open_dialogue", id); return true; }
    public Object sendDialogue(String... messages) { oracle.W.emit("send_dialogue", oracle.W.list((Object[]) messages)); return null; }
}
