package repro

fun e1() {
    foo {
        val floorId =
            listOfNotNull(local.floorId, placingDoor?.spot?.floorId).firstOrNull { plan?.floor(it) != null }
                ?: plan?.floors?.firstOrNull()?.id
    }
}

fun e2() {
    response.body<RelayRegistration>().let {
        DeviceCredentials(
            deviceId = it.deviceId,
            secret =
                it.secret
                    ?: throw FrigateResponseException(UiText.of(Res.string.error_relay_no_secret), technical = "Relay issued no secret"),
        )
    }
}

val p1 =
    S(
        "ic_notification_weather_snow",
        listOf(
            fill(CLOUD),
            fill(
                dot(7.5f, 17.2f, 1.15f) + dot(12f, 17.2f, 1.15f) + dot(16.5f, 17.2f, 1.15f) + dot(9.75f, 20.7f, 1.15f) +
                    dot(14.25f, 20.7f, 1.15f),
                accent = true,
            ),
        ),
    )
