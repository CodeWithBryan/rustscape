package content.global.skill.summoning.familiar;
/** Adapter: the case's declared familiar ("familiar": null, "plain" or "burden"). */
public final class FamiliarManager {
    /** Compile-only (FluffyCutscene's end). */
    public void dismiss() { throw new UnsupportedOperationException("not modelled"); }
    public boolean hasFamiliar() { return oracle.W.state.get("familiar") != null; }
    public Familiar getFamiliar() {
        Object kind = oracle.W.state.get("familiar");
        return kind == null ? null : "burden".equals(kind) ? new BurdenBeast() : new Familiar();
    }
}
