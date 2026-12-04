package test.pkg;

import android.content.Context;
import android.content.pm.ShortcutManager;

public class Track {
    public static void track(Context context, String id) {
        context.getSystemService(ShortcutManager.class).reportShortcutUsed(id);
    }
}
