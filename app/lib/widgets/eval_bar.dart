import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'theme.dart';

/// Sleek animated evaluation capsule with optional stacked WDL (Win/Draw/Loss) bar.
class EvalBar extends StatelessWidget {
  final Map<String, dynamic>? score;
  final List<int>? wdl;
  const EvalBar({super.key, required this.score, this.wdl});

  double _whiteShare() {
    if (score == null) return 0.5;
    final kind = score!['kind'];
    final value = (score!['value'] as num?)?.toDouble() ?? 0;
    if (kind == 'mate') {
      return value > 0 ? 1.0 : 0.0;
    }
    return (1.0 / (1.0 + math.exp(-0.00368208 * value))).clamp(0.04, 0.96);
  }

  String _label() {
    if (score == null) return '0.0';
    final kind = score!['kind'];
    final value = (score!['value'] as num?)?.toInt() ?? 0;
    if (kind == 'mate') {
      return value >= 0 ? 'M$value' : '-M${value.abs()}';
    }
    final pawns = value / 100.0;
    return '${pawns >= 0 ? '+' : ''}${pawns.toStringAsFixed(1)}';
  }

  @override
  Widget build(BuildContext context) {
    final p = ChessPalette.of(context);
    final share = _whiteShare();
    final hasWdl = wdl != null && wdl!.length == 3;
    final wdlTotal = hasWdl
        ? math.max(1, wdl![0] + wdl![1] + wdl![2])
        : 1;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Container(
          height: 22,
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(7),
            border: Border.all(color: p.border),
          ),
          clipBehavior: Clip.antiAlias,
          child: Stack(
            fit: StackFit.expand,
            children: [
              const ColoredBox(color: Color(0xff101418)),
              AnimatedFractionallySizedBox(
                duration: const Duration(milliseconds: 280),
                curve: Curves.easeOutCubic,
                alignment: Alignment.centerLeft,
                widthFactor: share,
                child: const DecoratedBox(
                  decoration: BoxDecoration(
                    gradient: LinearGradient(
                      colors: [Color(0xfff4f4f2), Color(0xffe2e6e1)],
                    ),
                  ),
                ),
              ),
              Center(
                child: Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 7,
                    vertical: 1,
                  ),
                  decoration: BoxDecoration(
                    color: share >= 0.5
                        ? Colors.black.withValues(alpha: 0.72)
                        : Colors.white.withValues(alpha: 0.14),
                    borderRadius: BorderRadius.circular(5),
                  ),
                  child: Text(
                    _label(),
                    style: const TextStyle(
                      fontSize: 11,
                      fontWeight: FontWeight.w800,
                      fontFamily: 'monospace',
                      color: Colors.white,
                      letterSpacing: 0.3,
                    ),
                  ),
                ),
              ),
            ],
          ),
        ),
        if (hasWdl) ...[
          const SizedBox(height: 5),
          ClipRRect(
            borderRadius: BorderRadius.circular(3),
            child: SizedBox(
              height: 4,
              child: Row(
                children: [
                  if (wdl![0] > 0)
                    Expanded(
                      flex: wdl![0],
                      child: ColoredBox(color: p.accent),
                    ),
                  if (wdl![1] > 0)
                    Expanded(
                      flex: wdl![1],
                      child: const ColoredBox(color: Colors.white38),
                    ),
                  if (wdl![2] > 0)
                    Expanded(
                      flex: wdl![2],
                      child: ColoredBox(color: p.threat),
                    ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 3),
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                'W ${(wdl![0] * 100 / wdlTotal).toStringAsFixed(0)}%',
                style: TextStyle(
                  fontSize: 10,
                  fontWeight: FontWeight.w600,
                  color: p.accent,
                ),
              ),
              Text(
                'D ${(wdl![1] * 100 / wdlTotal).toStringAsFixed(0)}%',
                style: const TextStyle(fontSize: 10, color: Colors.white54),
              ),
              Text(
                'L ${(wdl![2] * 100 / wdlTotal).toStringAsFixed(0)}%',
                style: TextStyle(
                  fontSize: 10,
                  fontWeight: FontWeight.w600,
                  color: p.threat,
                ),
              ),
            ],
          ),
        ],
      ],
    );
  }
}
