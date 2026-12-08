// A copy of oracle/quest-kit/stand-ins/core/game/component/Component.java (a port has one overlay folder): keep the two alike.
// The quest kit's Component: the dialogue-dsl stand-in with setCloseEvent answering the component, as the original
// does (Quest.finish opens `new Component(277).setCloseEvent(...)`).
package core.game.component;
import oracle.Rec;import java.util.*;import core.game.node.entity.player.Player;
public class Component {
 public static List<Component> all=new ArrayList<>();
 public final int ref;private int id;private CloseEvent closeEvent;
 public Component(int id){this.id=id;this.ref=all.size();all.add(this);}
 public int rawId(){return id;}public CloseEvent rawCloseEvent(){return closeEvent;}
 public int getId(){Rec.emit("id",ref);return id;}
 public CloseEvent getCloseEvent(){Rec.emit("closeEvent",ref);return closeEvent;}
 public Component setCloseEvent(CloseEvent e){Rec.emit("setCloseEvent",ref);closeEvent=e;return this;}
 /* ORIGINAL_METHOD core/game/component/Component.java :: public static void setUnclosable(Player p, Component c) { */
}
