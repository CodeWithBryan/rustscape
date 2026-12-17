package core.game.node.entity.combat;
// The BattleState shell SalarinTwistedNPC.checkImpact compiles against (never run).
public class BattleState {
    public static final class Spell {
        public int getSpellId() { throw new IllegalStateException("not driven"); }
    }
    public CombatStyle getStyle() { throw new IllegalStateException("not driven"); }
    public Spell getSpell() { throw new IllegalStateException("not driven"); }
    public void neutralizeHits() { throw new IllegalStateException("not driven"); }
    public int getEstimatedHit() { throw new IllegalStateException("not driven"); }
    public void setEstimatedHit(int hit) { throw new IllegalStateException("not driven"); }
    public int getMaximumHit() { throw new IllegalStateException("not driven"); }
}
