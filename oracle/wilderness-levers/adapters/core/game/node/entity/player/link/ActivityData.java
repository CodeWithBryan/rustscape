package core.game.node.entity.player.link;
import oracle.W;
/** Adapter: the case's `kolodion` flag. */
public final class ActivityData {
    public boolean hasKilledKolodion() { W.emit("hasKilledKolodion"); return W.flag("kolodion"); }
}
