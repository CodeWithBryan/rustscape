package content.global.skill.summoning.familiar;
import oracle.W;
/** The player's familiar (declared); removeDetails and dismiss are recorded. */
public final class FamiliarManager {
    public Familiar familiar;
    public Familiar getFamiliar() { return familiar; }
    public boolean hasFamiliar() { return familiar != null; }
    public void removeDetails(int itemId) { W.emit("removeDetails", itemId); }
    public void dismiss() { W.emit("dismiss"); }
}
