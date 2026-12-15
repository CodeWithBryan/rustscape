package content.global.skill.summoning.familiar;
/** Adapter: the case's declared familiar ("familiar": true or absent); every call is recorded. */
public final class FamiliarManager {
    public void dismiss() { oracle.W.emit("managerDismiss"); }
    public boolean hasFamiliar() { oracle.W.emit("hasFamiliar"); return Boolean.TRUE.equals(oracle.W.state.get("familiar")); }
    public Familiar getFamiliar() { oracle.W.emit("getFamiliar"); return Boolean.TRUE.equals(oracle.W.state.get("familiar")) ? oracle.W.familiar : null; }
}
