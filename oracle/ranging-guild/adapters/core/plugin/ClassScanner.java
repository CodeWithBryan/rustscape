package core.plugin;
import core.game.node.entity.npc.AbstractNPC;
import oracle.W;
/** Adapter: definePlugin recorded with the class and, for an AbstractNPC, the ids it claims. */
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) {
        if (plugin instanceof AbstractNPC) {
            int[] ids = ((AbstractNPC) plugin).getIds();
            Object[] boxed = new Object[ids.length];
            for (int i = 0; i < ids.length; i++) boxed[i] = ids[i];
            W.emit("definePlugin", plugin.getClass().getSimpleName(), boxed);
        } else {
            W.emit("definePlugin", plugin.getClass().getSimpleName());
        }
    }
}
