// Ernest the Chicken's copy of the content kit's Pulse: the constructors content calls and the abstract pulse(),
// plus stop() (FishfoodPlugin's pulse overrides it with super.stop() alone), compile-only: no case stops a pulse.
// A pulse submitted to GameWorld.Pulser (the quest kit's GameWorld) is recorded with its delay and run only by the
// case's pulse action.
package core.game.system.task;
public abstract class Pulse {
 private final int delay;
 public Pulse(){this(1);}
 public Pulse(int delay){this.delay=delay;}
 public Pulse(int delay,core.game.node.Node... checks){this.delay=delay;}
 public int getDelay(){return delay;}
 public abstract boolean pulse();
 public void stop(){throw new IllegalStateException("Pulse.stop is not modelled by the kit");}
}
