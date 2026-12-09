// Stand-in with the original ComponentPlugin's members (core/game/component/ComponentPlugin.java, an abstract
// Plugin<Object> with handle, open and fireEvent), so the kit's ComponentDefinition stand-in and the "component"
// action compile in every port's build. A port that compiles a ComponentPlugin lists the pinned file in its SOURCES,
// which replaces this one (ElnockInquisitorDialogue does).
package core.game.component;
import core.game.node.entity.player.Player;import core.plugin.Plugin;
public abstract class ComponentPlugin implements Plugin<Object> {
 public abstract boolean handle(final Player player,Component component,final int opcode,final int button,int slot,int itemId);
 public void open(Player player,Component component){}
 @Override public Object fireEvent(String identifier,Object... args){return null;}
}
