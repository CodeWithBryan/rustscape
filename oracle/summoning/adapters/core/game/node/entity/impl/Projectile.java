package core.game.node.entity.impl;
import core.game.node.entity.Entity;
/** Compile-only adapter for SummoningTrainingRoom's FluffyCutscene and FluffyDialogue, which no case runs: every member throws. */
public final class Projectile {
    public static Projectile magic(Entity start, Entity end, int gfx, int startHeight, int endHeight, int delay, int angle) { throw new UnsupportedOperationException("not modelled"); }
    public void send() { throw new UnsupportedOperationException("not modelled"); }
}
