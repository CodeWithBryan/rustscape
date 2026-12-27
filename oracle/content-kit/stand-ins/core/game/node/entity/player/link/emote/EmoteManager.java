// Recording stand-in for a player's EmoteManager: unlock(emote), recorded as "emoteUnlock" with the player's oid and
// the emote's name.
package core.game.node.entity.player.link.emote;
import oracle.Rec;
public final class EmoteManager {
 final int oid;public EmoteManager(int oid){this.oid=oid;}
 public void unlock(Emotes emote){Rec.emit("emoteUnlock",oid,emote.name());}
}
