package weather

import (
	"net/http"
	"testing"
)

func TestForecast(t *testing.T) {
	_, _ = http.Get("https://api.weather-test.dev/x")
}
