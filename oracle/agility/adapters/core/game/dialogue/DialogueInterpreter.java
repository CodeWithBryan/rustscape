package core.game.dialogue;
// open, sendDialogue and sendItemMessage are recorded.
public class DialogueInterpreter {
    // With arguments (BrimhavenDungeonListeners' npc and stage) they are recorded too: an entity by its label.
    public boolean open(int id, Object... args) {
        if (args.length == 0) {
            oracle.W.emit("open_dialogue", id);
            return true;
        }
        org.json.simple.JSONArray all = new org.json.simple.JSONArray();
        for (Object a : args) all.add(a instanceof core.game.node.Node ? oracle.W.label(a) : a);
        oracle.W.emit("open_dialogue_args", id, all);
        return true;
    }
    public Object sendItemMessage(core.game.node.item.Item item, String... messages) { oracle.W.emit("item_message", item.getId(), oracle.W.list((Object[]) messages)); return null; }
    public Object sendItemMessage(int itemId, String... messages) { return sendItemMessage(new core.game.node.item.Item(itemId), messages); }
    public Object sendDialogue(String... messages) { oracle.W.emit("send_dialogue", oracle.W.list((Object[]) messages)); return null; }
}
