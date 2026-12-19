# Priority

## Description

The priority of a card, one of three fixed levels.

## Values

```
low:
  label: Low
medium:
  label: Medium
high:
  label: High
```

## Default

medium

## Rules

- The values are exactly low, medium and high, stored in the board file under those lowercase names.
- A new card starts at the default priority, medium.
- The interface shows the label of a priority, Low, Medium or High, so priority is read from its text and never from shading alone.
