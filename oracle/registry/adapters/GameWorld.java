package core.game.world;
import core.auth.UserAccountInfo;
import core.game.system.task.Pulse;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
/**
 * The two GameWorld members AccountRegister reads: an authenticator that
 * records each call and answers from a set of taken names (as
 * canCreateAccountWith answers !checkUsernameTaken), and a pulser whose
 * submitted pulses the harness runs after the read, as the next tick would.
 */
public final class GameWorld {
    public static Authenticator authenticator = new Authenticator();
    public static Pulser pulser = new Pulser();
    public static Authenticator getAuthenticator() { return authenticator; }
    public static Pulser getPulser() { return pulser; }
}
