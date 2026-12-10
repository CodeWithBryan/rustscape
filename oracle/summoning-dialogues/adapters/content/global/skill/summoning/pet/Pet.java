package content.global.skill.summoning.pet;
/** A declared pet: its item id. */
public class Pet extends content.global.skill.summoning.familiar.Familiar {
    public int itemId;
    public Pet(String key, int id) { super(key, id); }
    public int getItemId() { return itemId; }
}
