package core.tools;

/** Adapter: StringUtils.plusS's body (the class's other members pull in the network packets). Not a port. */
public final class StringUtils {
    public static String plusS(String word) {
        if (word == null) {
            return null;
        }
        if (word.endsWith("s")) {
            return word;
        }
        if (word.endsWith("y")) {
            return word.substring(0, word.length() - 1) + "ies";
        }
        return word + "s";
    }
}
