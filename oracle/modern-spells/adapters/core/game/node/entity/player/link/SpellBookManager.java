package core.game.node.entity.player.link;
import core.game.node.entity.combat.spell.MagicSpell;
import java.util.HashMap;
import java.util.Map;
/** Adapter: the books (valueOf is the enum's), their interface ids and register/getSpell as the original's. */
public final class SpellBookManager {
    public enum SpellbookChangeSource { ALTAR, MAGIC_CAPE_PERK, SPELLBOOK_SWAP_CAST, SPELLBOOK_SWAP_RESTORE }
    public enum SpellBook {
        MODERN(192), ANCIENT(193), LUNAR(430);
        private final int interfaceId;
        private final Map<Integer, MagicSpell> spells = new HashMap<>();
        SpellBook(int interfaceId) { this.interfaceId = interfaceId; }
        public int getInterfaceId() { return interfaceId; }
        public static SpellBook forInterface(int id) { for (SpellBook b : values()) if (b.interfaceId == id) return b; return null; }
        public void register(int buttonId, MagicSpell spell) { spell.setSpellId(buttonId); spells.put(buttonId, spell); }
        public MagicSpell getSpell(int buttonId) { return spells.get(buttonId); }
        public Map<Integer, MagicSpell> getSpells() { return spells; }
    }
}
