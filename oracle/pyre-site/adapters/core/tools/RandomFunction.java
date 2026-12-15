package core.tools;

import core.game.node.item.ChanceItem;
import oracle.W;

/** Adapter: roll and getChanceItem answer the case's "rolls" and "chance" in order and record the call. Not a port. */
public final class RandomFunction {
    public static boolean roll(int chance) {
        boolean r = W.roll();
        W.emit("roll", chance, r);
        return r;
    }
    public static ChanceItem getChanceItem(ChanceItem[] items) {
        Integer i = W.chance();
        W.emit("getChanceItem", items.length, i);
        return i == null ? null : items[i];
    }
}
