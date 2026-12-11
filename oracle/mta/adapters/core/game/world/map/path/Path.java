package core.game.world.map.path;
import java.util.ArrayList;
import java.util.List;
public final class Path {
    final boolean successful, moveNear; final List<Object> points = new ArrayList<>();
    Path(boolean s, boolean n, int count) { successful = s; moveNear = n; for (int i = 0; i < count; i++) points.add(i); }
    public boolean isSuccessful() { return successful; } public boolean isMoveNear() { return moveNear; } public List<Object> getPoints() { return points; }
}
