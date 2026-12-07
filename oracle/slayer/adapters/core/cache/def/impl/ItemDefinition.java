package core.cache.def.impl;

import oracle.Handlers;

/** Adapter: the definition's option handlers, recorded. */
public final class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public Handlers getHandlers() { return new Handlers("item", id); }
}
