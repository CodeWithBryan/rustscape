// Compile-only stand-in for SpellBookManager.SpellBook (WizardTowerPlugin's wizard NPC): getSpell is not modelled
// and fails if a case reaches it.
package core.game.node.entity.player.link;
public class SpellBookManager {
 public enum SpellBook { MODERN, ANCIENT, LUNAR;
  public Object getSpell(int button){throw new IllegalStateException("SpellBook.getSpell is not modelled by the kit");} }
}
