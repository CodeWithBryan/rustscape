package core.game.node.entity.player.link.quest;

import oracle.W;

/** Adapter: the declared quest points ("qp"). */
public final class QuestRepository {
    public int getAvailablePoints() { W.emit("questPoints"); return W.number("qp"); }
}
