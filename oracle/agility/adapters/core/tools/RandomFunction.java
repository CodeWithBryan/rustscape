package core.tools;
// random(a, b) is recorded and answered by the case's "rf" (a when it has none).
public class RandomFunction {
    // randomize(value): recorded, the case's "rz" answers in order (0 once they run out or without them).
    public static int randomize(int value) {
        oracle.W.emit("randomize", value);
        return oracle.W.nextRandomize();
    }
    /* SKILL_SUCCESS_CHANCE */
    // random(double a, double b): recorded, the case's "rd" answers in order (a once they run out or without them).
    public static int drawn;
    public static final double random(double a, double b) {
        oracle.W.emit("random_double", oracle.W.bits(a), oracle.W.bits(b));
        Object all = oracle.W.state.get("rd");
        if (!(all instanceof org.json.simple.JSONArray) || drawn >= ((org.json.simple.JSONArray) all).size()) return a;
        return ((Number) ((org.json.simple.JSONArray) all).get(drawn++)).doubleValue();
    }
    public static final int random(int a, int b) {
        oracle.W.emit("random_function", a, b);
        return oracle.W.state.containsKey("rf") ? oracle.W.number("rf") : a;
    }
}
