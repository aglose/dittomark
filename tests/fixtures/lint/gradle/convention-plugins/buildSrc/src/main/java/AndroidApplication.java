import org.gradle.api.Plugin;
import org.gradle.api.Project;

/** A convention plugin: the module's build script never names the Android plugin. */
public class AndroidApplication implements Plugin<Project> {
    @Override
    public void apply(Project project) {
        project.getPluginManager().apply("com.android.application");
    }
}
