package core.cache.def.impl;

/** The patch definitions a case declares: a node's varbit and children, a child's name. */
public final class SceneryDefinition {
    private final int id;
    public final String name;
    private final int varbit;
    public final int[] childrenIds;

    private SceneryDefinition(int id) {
        this.id = id;
        this.name = oracle.W.defName(id);
        this.varbit = oracle.W.defVarbit(id);
        this.childrenIds = oracle.W.defChildren(id);
    }
    public static SceneryDefinition forId(int id) { return new SceneryDefinition(id); }
    public int getId() { return id; }
    public String getName() { return name; }
    public int getVarbitID() { return varbit; }
    public java.util.Map<String, Object> getHandlers() { return new oracle.W.Handlers(id); }
    public static void setOptionHandler(String name, core.game.interaction.OptionHandler handler) { oracle.W.emit("setOptionHandler", name); }
    /* CHILD_AT_INDEX */
}
