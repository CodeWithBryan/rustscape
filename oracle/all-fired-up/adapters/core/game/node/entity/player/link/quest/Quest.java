package core.game.node.entity.player.link.quest;

import content.data.Quests;
import core.game.node.entity.player.Player;
import oracle.W;

/** Adapter: a registered quest's stage members (Quest.java's getStage, isStarted, isCompleted, setStage, start). */
public class Quest {
    public final Quests quest;
    public Quest(Quests quest) { this.quest = quest; }
    public int getStage(Player p) { return p.getQuestRepository().getStage(quest); }
    public boolean isStarted(Player p) { return getStage(p) > 0 && getStage(p) < 100; }
    public boolean isCompleted(Player p) { return getStage(p) >= 100; }
    public void setStage(Player p, int stage) { p.getQuestRepository().setStage(this, stage); }
    public void start(Player p) {
        p.getQuestRepository().setStage(this, 10);
        p.getQuestRepository().syncronizeTab(p);
    }
    public void finish(Player p) { W.emit("questFinish", p.name, quest.name()); }
}
