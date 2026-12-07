package core.tools;
// random(a, b) is recorded and answered by the case's "rf" (a when it has none).
public class RandomFunction {
    // randomize(value): recorded, the case's "rz" answers in order (0 once they run out or without them).
    public static int randomize(int value) {
        oracle.W.emit("randomize", value);
        return oracle.W.nextRandomize();
    }
    public static final int random(int a, int b) {
        oracle.W.emit("random_function", a, b);
        return oracle.W.state.containsKey("rf") ? oracle.W.number("rf") : a;
    }
}
