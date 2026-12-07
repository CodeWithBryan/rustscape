package core.game.dialogue;

/** Adapter: the expressions the farming classes name, with the original's animation ids. */
public enum FacialExpression {
    OLD_NORMAL(594), FRIENDLY(9844), NEUTRAL(9808), HAPPY(9847), ASKING(9827);
    private final int animationId;
    FacialExpression(int animationId) { this.animationId = animationId; }
    public int getAnimationId() { return animationId; }
}
