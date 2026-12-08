package core.game.node.entity.combat.equipment;
// The battle state's weapon: the case's id and name (unrecorded getters).
public class Weapon {
    private final int id; private final String name;
    public Weapon(int id, String name) { this.id = id; this.name = name; }
    public int getId() { return id; }
    public String getName() { return name; }
}
