package core.cache.def.impl;

/** Adapter: getNoteId answers the case's declared note ids (recorded). */
public final class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public int getNoteId() { return oracle.W.noteId(id); }
}
