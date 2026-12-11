package core.tools;
/** Adapter: isPlusN, copied from the original. */
public final class StringUtils {
    public static boolean isPlusN(String word) {
        if (word == null) return false;
        String s = word.toLowerCase();
        return s.charAt(0) == 'a' || s.charAt(0) == 'e' || s.charAt(0) == 'i' || s.charAt(0) == 'o' || s.charAt(0) == 'u' || (s.charAt(0) == 'h' && s.length() > 1 && s.charAt(1) != 'e');
    }
}
