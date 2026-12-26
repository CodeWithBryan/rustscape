// Azzanadra's port (oracle/azzanadra-dialogue): the content kit's SpellBookManager stand-in (the SpellBook enum, its
// getSpell not modelled) plus the two members the quest's end calls: setSpellBook(book), recorded "setSpellBook"
// with the book's name, and update(player), recorded "spellBookUpdate" (the tab and varbit 357 are the spells port's).
package core.game.node.entity.player.link;
public class SpellBookManager {
 public enum SpellBook { MODERN, ANCIENT, LUNAR;
  public Object getSpell(int button){throw new IllegalStateException("SpellBook.getSpell is not modelled by the kit");} }
 final int oid;
 public SpellBookManager(int oid){this.oid=oid;}
 public void setSpellBook(SpellBook book){oracle.Rec.emit("setSpellBook",oid,book.name());}
 public void update(core.game.node.entity.player.Player player){oracle.Rec.emit("spellBookUpdate",oid,player.oid);}
}
