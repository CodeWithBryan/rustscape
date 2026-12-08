package core.game.node.entity.skill;
/** Adapter: the pinned skill constants; getLevel answers the declared level. */
public final class Skills {
    /* SKILL_CONSTANTS */
    public void decrementPrayerPoints(double amount) { oracle.W.emit("decrementPrayer", oracle.W.bits(amount)); }
    public int getLevel(int skill) {
        oracle.W.emit("level", skill);
        return oracle.W.number("level");
    }
}
