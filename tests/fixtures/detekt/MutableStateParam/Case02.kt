// errors when a Composable has primitive MutableState parameters

@Composable
fun Something(
    a: MutableIntState,
    b: MutableFloatState,
    c: MutableDoubleState,
    d: MutableLongState
) {}
