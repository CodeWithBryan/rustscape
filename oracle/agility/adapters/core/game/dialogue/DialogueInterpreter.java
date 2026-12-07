package core.game.dialogue;
// open, sendDialogue and sendItemMessage are recorded.
public class DialogueInterpreter {
    public boolean open(int id, Object... args) { oracle.W.emit("open_dialogue", id); return true; }
    public Object sendItemMessage(core.game.node.item.Item item, String... messages) { oracle.W.emit("item_message", item.getId(), oracle.W.list((Object[]) messages)); return null; }
    public Object sendItemMessage(int itemId, String... messages) { return sendItemMessage(new core.game.node.item.Item(itemId), messages); }
    public Object sendDialogue(String... messages) { oracle.W.emit("send_dialogue", oracle.W.list((Object[]) messages)); return null; }
}
