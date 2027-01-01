# Pulse study | synthetic data
library(ggplot2)
set.seed(42)

# Two signals sampled over time
pulse <- expand.grid(
  minute = 0:30,
  group = c("Control", "Pulse"),
  run = 1:12
)
pulse$peak <- with(pulse,
  exp(-((minute - 12) / 6)^2))
pulse$level <- with(pulse,
  1 + peak * ifelse(group == "Pulse", 5, 2) +
    rnorm(nrow(pulse), 0, 0.48))
pulse$readout <- with(pulse,
  0.8 * level + rnorm(nrow(pulse), 0, 0.6))

ink <- "#172D49"
blue <- "#1078A7"
coral <- "#ED5B41"
palette <- c(Control = blue, Pulse = coral)
paper <- theme_minimal(base_size = 9) +
  theme(
    plot.title.position = "plot",
    plot.title = element_text(
      face = "bold", colour = ink),
    panel.grid.minor = element_blank(),
    panel.grid.major = element_line(
      colour = "#E4EDF1", linewidth = 0.25),
    legend.position = "none"
  )

# A | Mean response and spread
A_Response <- ggplot(pulse,
    aes(minute, level, colour = group, fill = group)) +
  stat_summary(fun.data = function(x)
    data.frame(y = mean(x), ymin = mean(x) - sd(x),
               ymax = mean(x) + sd(x)),
    geom = "ribbon", colour = NA, alpha = 0.22) +
  stat_summary(fun = mean, geom = "line", linewidth = 0.85) +
  scale_colour_manual(values = palette) +
  scale_fill_manual(values = palette) +
  labs(title = "Signal over time", x = "Time (min)", y = "Signal") +
  paper

# B | Individual observations
B_Readout <- ggplot(pulse, aes(level, readout, colour = group)) +
  geom_point(alpha = 0.5, size = 0.9, stroke = 0) +
  scale_colour_manual(values = palette) +
  labs(title = "Paired readings", x = "Signal", y = "Readout") +
  paper

# C | Distribution near the peak
peak <- subset(pulse, minute >= 8 & minute <= 16)
C_Density <- ggplot(peak, aes(level, fill = group, colour = group)) +
  geom_density(alpha = 0.4, linewidth = 0.65) +
  scale_colour_manual(values = palette) +
  scale_fill_manual(values = palette) +
  labs(title = "Peak distributions", x = "Signal", y = "Density") +
  paper

# D | Each row is one run
D_Runs <- ggplot(subset(pulse, group == "Pulse"),
    aes(minute, run, fill = level)) +
  geom_tile(colour = "white", linewidth = 0.09) +
  scale_fill_gradient2(low = blue, mid = "#FFF4D5",
    high = coral, midpoint = 3.4) +
  scale_x_continuous(expand = c(0, 0)) +
  scale_y_continuous(expand = c(0, 0), breaks = c(1, 4, 8, 12)) +
  labs(title = "Pulse replicates", x = "Time (min)", y = "Run") +
  paper
