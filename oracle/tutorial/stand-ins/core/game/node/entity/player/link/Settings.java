// Recording stand-in for the player's Settings: toggleMouseButton() (CharacterDesign's buttons 37 and 40).
package core.game.node.entity.player.link;
import oracle.Rec;
public class Settings {
 final int oid;public Settings(int oid){this.oid=oid;}
 public void toggleMouseButton(){Rec.emit("toggleMouseButton",oid);}
}
