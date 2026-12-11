package core.tools;

import oracle.W;

/** RandomFunction.roll(chance): the case's declared answer. */
public class RandomFunction {
    public static boolean roll(int chance) { W.emit("roll", chance); return W.roll(); }
}
