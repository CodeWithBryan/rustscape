// Recording stand-in for an entity's Animator: forceAnimation(animation), recorded as "forceAnimation" with the
// entity (a player's oid, or ["npc", oid]) and the animation; and the Priority constants as the original declares
// them. Not a port of Animator.
package core.game.node.entity.impl;
import oracle.Rec;
public class Animator {
 public enum Priority { LOW, MID, HIGH, VERY_HIGH }
 private final Object who;
 public Animator(Object who){this.who=who;}
 public void forceAnimation(core.game.world.update.flag.context.Animation a){Rec.emit("forceAnimation",who,a==null?null:a.rec());}
}
