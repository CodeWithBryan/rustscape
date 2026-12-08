package content.global.skill.summoning.familiar;
/** Adapter: the case's declared familiar ("familiar": null, "plain" or "burden"). */
public final class FamiliarManager {
    /** Compile-only (FluffyCutscene's end). */
    public void dismiss() { throw new UnsupportedOperationException("not modelled"); }
    /** eat(foodId, pet): recorded (world/familiars' corpus covers its body). */
    public void eat(int foodId, content.global.skill.summoning.pet.Pet pet) { oracle.W.emit("eat", foodId); }
    /** summon(item, pet): recorded (world/familiars' corpus covers its body). */
    public void summon(core.game.node.item.Item item, boolean pet) { oracle.W.emit("summon", item.getId(), item.getAmount(), pet); }
    public boolean hasFamiliar() { return oracle.W.state.get("familiar") != null; }
    public Familiar getFamiliar() {
        Object kind = oracle.W.state.get("familiar");
        return kind == null ? null : "burden".equals(kind) ? new BurdenBeast() : new Familiar();
    }
}
