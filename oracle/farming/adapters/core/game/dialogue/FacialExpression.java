package core.game.dialogue;

/** Adapter: the expressions the leprechaun classes name, with the original's animation ids. */
public enum FacialExpression {
    OLD_NORMAL(594), FRIENDLY(9844);
    private final int animationId;
    FacialExpression(int animationId) { this.animationId = animationId; }
    public int getAnimationId() { return animationId; }
}
