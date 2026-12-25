package core.game.world.map.path;
/** Adapter (compile-only): the clipping supplier Direction.canMoveFrom takes. */
public interface ClipMaskSupplier {
    int getClippingFlag(int z, int x, int y);
}
