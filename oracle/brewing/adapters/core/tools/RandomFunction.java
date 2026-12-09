// Recording shell of RandomFunction: random(max) records the bound and answers the case's next "rolls" value
// (1 once they run out); the original's guard for a bound <= 0 is kept. Not a port of the generator.
package core.tools;
public final class RandomFunction {
 public static final int random(int maxValue){oracle.W.emit("random",maxValue);if(maxValue<=0)return 0;return oracle.W.roll();}
}
