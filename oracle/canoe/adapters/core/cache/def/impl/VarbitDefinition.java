package core.cache.def.impl;

/** Adapter: a varbit definition: only its id is read. */
public class VarbitDefinition {
    private final int id;

    public VarbitDefinition(int id) {
        this.id = id;
    }

    public int getId() {
        return id;
    }
}
