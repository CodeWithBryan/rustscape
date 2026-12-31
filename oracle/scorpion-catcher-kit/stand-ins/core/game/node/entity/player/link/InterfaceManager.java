// Scorpion Catcher's InterfaceManager: the quest kit's (below) plus the original openComponent(id), whose body is
// open(new Component(id)) (ThormacDialogue's enchanting interface).
// The quest kit's InterfaceManager: the dialogue-dsl stand-in plus open(Component), recorded as "openComponent"
// (Quest.finish's reward screen), and openInfoBars, recorded as "openInfoBars".
package core.game.node.entity.player.link;
import oracle.Rec;import core.game.component.Component;
public class InterfaceManager {
 public final int oid;private Component chatbox;public final Component base;
 public InterfaceManager(int oid){this.oid=oid;this.base=new Component(137);this.chatbox=base;}
 public Component rawChatbox(){return chatbox;}
 public Component openChatbox(int iface){chatbox=new Component(iface);Rec.emit("open",oid,iface,chatbox.ref);return chatbox;}
 public boolean closeChatbox(){Rec.emit("closeChatbox",oid);chatbox=base;return true;}
 public Component open(Component c){Rec.emit("openComponent",oid,c.rawId(),c.ref,c.rawCloseEvent()!=null);return c;}
 /* ORIGINAL_METHOD core/game/node/entity/player/link/InterfaceManager.java :: public Component openComponent(int componentId) */
 public void openInfoBars(){Rec.emit("openInfoBars",oid);}
 public Component getChatbox(){Rec.emit("chatbox",oid);return chatbox;}
}
