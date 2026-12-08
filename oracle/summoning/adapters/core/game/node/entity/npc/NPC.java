package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
/** Compile-only adapter for SummoningTrainingRoom's FluffyCutscene and FluffyDialogue, which no case runs: every member throws. */
public class NPC extends Entity {
    public static NPC create(int id, Location location, Object... args) { throw new UnsupportedOperationException("not modelled"); }
    @Override public int getId() { throw new UnsupportedOperationException("not modelled"); }
    public void init() { throw new UnsupportedOperationException("not modelled"); }
    public boolean animate(Animation animation) { throw new UnsupportedOperationException("not modelled"); }
}
