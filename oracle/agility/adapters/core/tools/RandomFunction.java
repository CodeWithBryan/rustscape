package core.tools;
// random(a, b) is recorded and answered by the case's "rf" (a when it has none).
public class RandomFunction {
    public static final int random(int a, int b) {
        oracle.W.emit("random_function", a, b);
        return oracle.W.state.containsKey("rf") ? oracle.W.number("rf") : a;
    }
}
