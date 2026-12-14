package oracle;

import java.io.BufferedReader;
import java.io.File;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.charset.StandardCharsets;

/**
 * Runs each case in a class loader of its own over the compiled classes
 * (args[0]): every static of the original (the rooms' player lists and
 * pulses, the dummy, the catapult's attack) starts fresh for every case.
 */
public final class Boot {
    public static void main(String[] args) throws Throwable {
        URL[] classes = { new File(args[0]).toURI().toURL() };
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        PrintStream out = new PrintStream(System.out, false, "UTF-8");
        for (String line; (line = in.readLine()) != null; ) {
            if (line.isEmpty()) continue;
            try (URLClassLoader loader = new URLClassLoader(classes, Boot.class.getClassLoader())) {
                Class<?> oracle = Class.forName("oracle.Oracle", true, loader);
                out.println((String) oracle.getMethod("run", String.class).invoke(null, line));
            }
        }
        out.flush();
    }
}
