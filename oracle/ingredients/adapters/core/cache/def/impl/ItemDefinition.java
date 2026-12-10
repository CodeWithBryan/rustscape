package core.cache.def.impl;
/** Adapter: a declared name of the id (the corpus's table), not the cache's. */
public final class ItemDefinition {
    public static final String[][] NAMES = {
        /* NAMES */
    };
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public static String declared(int id) {
        String key = Integer.toString(id);
        for (String[] row : NAMES) if (row[0].equals(key)) return row[1];
        return null;
    }
    public String getName() { return declared(id); }
}
