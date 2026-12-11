package case16

import androidx.compose.runtime.Composable
import com.example.dependency.CompiledContent

@Composable
fun Wrapper(content: CompiledContent, value: String) = content.Render(value)
