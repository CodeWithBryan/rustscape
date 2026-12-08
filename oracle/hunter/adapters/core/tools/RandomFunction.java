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
    /** getRandom(maxValue): the original's Math.random() is unseeded; the case declares the draw. */
    public static final int getRandom(int maxValue) { return oracle.W.mathRandom(maxValue); }
}
