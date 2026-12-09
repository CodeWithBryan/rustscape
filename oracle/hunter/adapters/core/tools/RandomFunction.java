package core.tools;
import core.game.node.item.ChanceItem;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
/** Adapter shell around the pinned random(int), random(int, int), roll, getRandomElement and randomize getChanceItem, random(double, double) and getSkillSuccessChance; RANDOM draws from the case. */
public class RandomFunction {
    public static final java.util.Random RANDOM = new oracle.W.Draws();
    /* RANDOM_MAX */
    /* ROLL */
    /* RANDOM_ELEMENT */
    /* RANDOMIZE */
    /* RANDOM_RANGE */
    /* GET_CHANCE_ITEM */
    /* RANDOM_DOUBLE */
    /* SKILL_SUCCESS */
    /** randomDouble(max): the original's ThreadLocalRandom is unseeded; the case's next "tdoubles" entry answers it. */
    public static final double randomDouble(double maxValue) {
        org.json.simple.JSONArray draws = (org.json.simple.JSONArray) oracle.W.state.get("tdoubles");
        double v = ((Number) draws.remove(0)).doubleValue();
        oracle.W.emit("threadRandom", oracle.W.bits(maxValue), oracle.W.bits(v));
        return v;
    }
    /** getRandom(maxValue): the original's Math.random() is unseeded; the case declares the draw. */
    public static final int getRandom(int maxValue) { return oracle.W.mathRandom(maxValue); }
}
