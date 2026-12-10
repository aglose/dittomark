package test.pkg

import android.view.View
import org.junit.Test
import java.util.Date
import kotlin.math.abs
import androidx.compose.Foo as Bar

class Classifier(
    private val sessionObserver: SessionObserver,
) {
    init {
        sessionObserver.addListener(
            object : SessionListener {
                override suspend fun onSessionDeleted(
                    userId: String,
                    wasLastSession: Boolean,
                ) {
                    if (sessionId.value == userId) {
                        clear()
                    }
                }
            },
        )
    }

    fun classify(
        name: String,
        section: BodyPart? = null,
    ): Classification {
        val (primary, secondary) = muscles(n, part)
        val isolation = secondary.isEmpty() || primary == Muscle.BICEPS || primary == Muscle.FOREARMS || primary == Muscle.CALVES_AND_MORE
        val small = primary in SMALL
        return Classification(isolation, small)
    }

    val changePercent: Double get() = if (previousClose == 0.0) 0.0 else change / previousClose * 100.0 + somethingElseThatIsLong + andMore

    fun render() {
        WithTooltip(label, Modifier.matchParentSize()) {
            Box(contentAlignment = Alignment.Center) {
                Icon(
                    icon,
                    contentDescription = label,
                    tint = if (enabled) tint else AtlasTheme.colors.textFaint.copy(alpha = 0.35f),
                    modifier =
                        Modifier.size(size * 0.5f),
                )
            }
        }
        buildConfigField(
            "boolean",
            "IN_PROCESS_TRACING",
            providers.gradleProperty("homesafe.tracing").getOrElse("false"),
            providers.gradleProperty("x"),
        )
        parts =
            heads.map { (name, counts, size) ->
                MeshPart(name, at, vertexBytes, at + vertexBytes, indexBytes, size, somethingElse, andAnotherArgument).also {
                    at +=
                        vertexBytes + indexBytes
                }
            }
    }

    @Composable
    fun Preview(
        @PreviewParameter(AnalyticsPreferencesStatePreviewParamProviderWithALongName::class) state: AnalyticsPreferencesState,
        modifier: Modifier,
    ) {
        val title =
            when (item) {
                Item.Public -> {
                    stringResource(
                        R.string.screen_create_room_room_access_section_public_option_title_that_is_really_long_enough,
                    )
                }

                is Item.Restricted -> {
                    stringResource(R.string.restricted)
                }

                else -> {
                    "other"
                }
            }
        assertThat(
            awaitItem().verificationState.someOtherPropertyWithLongName.andAnother,
        ).isEqualTo(UserProperties.VerificationState.Verified)
    }
}

val a =
    foo(1)
val b =
    foo(1)
val c =
    foo(bar(1))

fun d(a: Int) = 1
