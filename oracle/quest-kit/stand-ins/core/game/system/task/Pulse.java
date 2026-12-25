// The quest kit's Pulse: the content kit's recording stand-in (the constructors content calls and the abstract
// pulse()) plus the original's no-argument constructor, a delay of 1 (ManniDialogue's DrinkingPulse). A pulse
// submitted to the quest kit's GameWorld (Pulser.submit or GameWorld.submit) is recorded with its delay and never run:
// what it does a tick later is not part of the action that submitted it.
package core.game.system.task;
public abstract class Pulse {
 private final int delay;
 public Pulse(){this(1);}
 public Pulse(int delay){this.delay=delay;}
 public Pulse(int delay,core.game.node.Node... checks){this.delay=delay;}
 public int getDelay(){return delay;}
 public abstract boolean pulse();
}
