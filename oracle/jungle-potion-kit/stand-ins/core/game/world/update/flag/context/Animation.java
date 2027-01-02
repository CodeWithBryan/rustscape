// The Jungle Potion builds' Animation: the content kit's (oracle/content-kit/stand-ins/core/game/world/update/flag/
// context/Animation.java, unchanged below) plus a compile-only getDuration (JunglePotionListeners' findHerb, which
// no case reaches: its queued script is recorded, never run).
// Recording stand-in for Animation: the constructors content calls (Animation(id), Animation(id, priority),
// Animation(id, delay), Animation(id, delay, priority), Animation.create(id)); the priority defaults to MID as in
// the original. A recorded animation is [id, PRIORITY] (the delay is not part of the content services' record).
package core.game.world.update.flag.context;
import core.game.node.entity.impl.Animator.Priority;import java.util.Arrays;import java.util.List;
public class Animation {
 private final int id;private final int delay;private final Priority priority;
 public Animation(int id){this(id,0,Priority.MID);}
 public Animation(int id,Priority priority){this(id,0,priority);}
 public Animation(int id,int delay){this(id,delay,Priority.MID);}
 public Animation(int id,int delay,Priority priority){this.id=id;this.delay=delay;this.priority=priority;}
 public static Animation create(int id){return new Animation(id);}
 public int getId(){return id;}
 public Priority getPriority(){return priority;}
 public int getDuration(){throw new IllegalStateException("Animation.getDuration is compile-only in this build");}
 public List<Object> rec(){return Arrays.asList(id,priority.name());}
}
