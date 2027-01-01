package oracle;
import java.util.List;
/** Shadows java.util.Collections in the DemonSlayer adapter: shuffle(list) is the JDK's body for a random-access list
 * (for i from size down to 2, swap(i - 1, nextInt(i))) over a generator that records each nextInt bound and answers
 * the case's next "draws" value (absent: 0). */
public final class Collections {
    public static void shuffle(List<?> list) {
        for (int i = list.size(); i > 1; i--) swap(list, i - 1, W.nextInt(i));
    }
    @SuppressWarnings({"rawtypes", "unchecked"})
    private static void swap(List<?> list, int i, int j) {
        final List l = list;
        l.set(i, l.set(j, l.get(i)));
    }
}
