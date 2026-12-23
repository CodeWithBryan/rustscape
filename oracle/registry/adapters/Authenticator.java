package core.game.world;
import core.auth.UserAccountInfo;
import core.game.system.task.Pulse;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
/** GameWorld.getAuthenticator() for the oracle: records each call. */
public final class Authenticator {
    public final Set<String> taken = new HashSet<String>();
    public final List<String> checked = new ArrayList<String>();
    public final List<String[]> created = new ArrayList<String[]>();
    public boolean canCreateAccountWith(UserAccountInfo info) {
        checked.add(info.getUsername());
        return !taken.contains(info.getUsername());
    }
    public boolean createAccountWith(UserAccountInfo info) {
        created.add(new String[] {info.getUsername(), info.getPassword()});
        taken.add(info.getUsername());
        return true;
    }
}
