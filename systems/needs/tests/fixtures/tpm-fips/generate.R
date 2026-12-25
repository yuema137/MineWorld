# Offline oracle for PS-1: FIPS's TPM over two schedules, written as CSV (data, not code).
# Usage: Rscript fixture.R <out-dir>
suppressMessages({library(FIPS); library(dplyr); library(lubridate)})
args <- commandArgs(trailingOnly = TRUE)
out <- args[[1]]
p <- TPM_make_pvec()
start <- ymd_hms("2000-01-01 07:00:00", tz = "UTC")
to_T <- function(s) 1000 * (p[["ha"]] - s) / (p[["ha"]] - p[["la"]])
run <- function(sleeps, end) {
  df <- parse_sleeptimes(sleeps, start, end, roundvalue = 1,
    sleep.start.col = "sleep.start", sleep.end.col = "sleep.end", sleep.id.col = "sleep.id")
  FIPS_simulate(df, modeltype = "TPM", pvec = p)
}
write <- function(sim, name) {
  rows <- sim %>% mutate(minute = as.integer(round(as.numeric(difftime(datetime, start, units = "mins"))))) %>%
    filter(minute %% 15 == 0) %>%
    transmute(minute, awake = as.integer(wake_status), status_minutes = as.integer(round(status_duration * 60)),
              s = round(s, 6), c = round(c, 6), u = round(u, 6), w = round(w, 6),
              tiredness = round(to_T(s), 3), kss = round(KSS, 6))
  write.csv(rows, file.path(out, name), row.names = FALSE, quote = FALSE)
}
# A: 72 h continuous wake from S0 at 07:00 (a closing sleep after, which FIPS needs, is not sampled).
a <- run(tibble::tibble(sleep.id = 1L, sleep.start = start + hours(72), sleep.end = start + hours(73)),
         start + hours(73))
write(a %>% filter(datetime < start + hours(72)), "continuous-wake-72h.csv")
# B: 7 nights asleep 23:00-07:00, then awake from day 8 07:00 for 48 h.
nights <- tibble::tibble(sleep.id = 1:7, sleep.start = start + hours(16) + days(0:6),
                         sleep.end = start + days(1:7))
b <- run(bind_rows(nights, tibble::tibble(sleep.id = 8L, sleep.start = start + days(9), sleep.end = start + days(9) + hours(1))),
         start + days(9) + hours(1))
write(b %>% filter(datetime < start + days(9)), "nights-then-wake.csv")
# Crossings after day 8 07:00 at 1-minute resolution: the first minute whose 10*KSS rounds (half up) to at
# least each threshold.
wake8 <- start + days(7)
bw <- b %>% filter(datetime >= wake8, datetime < start + days(9)) %>%
  mutate(minute = as.integer(round(as.numeric(difftime(datetime, wake8, units = "mins")))), tenths = floor(10 * KSS + 0.5))
cross <- do.call(rbind, lapply(c(55, 65, 75, 85, 95), function(th) {
  m <- bw$minute[which(bw$tenths >= th & bw$minute > 120)[1]]
  data.frame(threshold_tenths = th, minute_after_wake = m)
}))
s_wake8 <- b$s[b$datetime == wake8]
cross <- rbind(cross, data.frame(threshold_tenths = -1, minute_after_wake = round(to_T(s_wake8), 3)))
write.csv(cross, file.path(out, "crossings-after-day-8-wake.csv"), row.names = FALSE, quote = FALSE)
# Recovery asleep from tiredness 804 to 150, at 1-minute resolution, by FIPS's own sleep function.
s0 <- p[["ha"]] - 0.804 * (p[["ha"]] - p[["la"]])
mins <- 0:(24 * 60)
tt <- sapply(mins, function(m) to_T(FIPS:::TPM_Spfun(p[["ha"]], p[["g"]], p[["bl"]], s0, m / 60)))
rec <- data.frame(from_tiredness = 804, to_tiredness = 150, minute = mins[which(tt <= 150)[1]],
                  tiredness_at_60 = round(tt[61], 3), tiredness_at_600 = round(tt[601], 3))
write.csv(rec, file.path(out, "recovery-804-to-150.csv"), row.names = FALSE, quote = FALSE)
cat(sprintf("FIPS %s R %s\n", as.character(packageVersion("FIPS")), R.version.string))
