package core.plugin;
import java.lang.annotation.*;
/** Adapter: the class-scan marker. */
@Retention(RetentionPolicy.RUNTIME)
@Target(ElementType.TYPE)
public @interface Initializable {}
