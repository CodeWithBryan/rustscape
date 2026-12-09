// The dialogue-dsl InterfaceManager (copied: keep the two alike) plus open(Component), recorded as "openComponent"
// as the quest kit's records it, and close(), recorded as "close" and answering true (the original closes the open
// window: the kit models none), for ElnockInquisitorDialogue's exchange.
package core.game.node.entity.player.link;
import oracle.Rec;import core.game.component.Component;
public class InterfaceManager {
 public final int oid;private Component chatbox;public final Component base;
 public InterfaceManager(int oid){this.oid=oid;this.base=new Component(137);this.chatbox=base;}
 public Component rawChatbox(){return chatbox;}
 public Component openChatbox(int iface){chatbox=new Component(iface);Rec.emit("open",oid,iface,chatbox.ref);return chatbox;}
 public boolean closeChatbox(){Rec.emit("closeChatbox",oid);chatbox=base;return true;}
 public Component open(Component c){Rec.emit("openComponent",oid,c.rawId(),c.ref,c.rawCloseEvent()!=null);return c;}
 public boolean close(){Rec.emit("close",oid);return true;}
 public Component getChatbox(){Rec.emit("chatbox",oid);return chatbox;}
}
