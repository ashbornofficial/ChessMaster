import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'theme.dart';

/// Interactive advantage timeline graph (Lichess/Chess.com style).
/// Uses active [ChessPalette] tokens and lets users click any ply to inspect it.
class EvalChart extends StatelessWidget {
  final List<Map<String, dynamic>> history;
  final int? selectedPly;
  final ValueChanged<int>? onSelectPly;

  const EvalChart({
    super.key,
    required this.history,
    this.selectedPly,
    this.onSelectPly,
  });

  double _normalizeEval(Map<String, dynamic> entry) {
    final mate = entry['eval_mate'] as num?;
    if (mate != null) return mate >= 0 ? 1.0 : -1.0;
    final cp = (entry['eval_cp'] as num?)?.toDouble() ?? 0.0;
    return (2.0 / (1.0 + math.exp(-0.00368208 * cp)) - 1.0).clamp(-1.0, 1.0);
  }

  @override
  Widget build(BuildContext context) {
    if (history.length < 2) return const SizedBox.shrink();
    final p = ChessPalette.of(context);
    final values = history.map(_normalizeEval).toList();
    return Container(
      padding: const EdgeInsets.all(10),
      decoration: BoxDecoration(
        color: p.canvas.withValues(alpha: 0.65),
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: p.border),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const Row(
            children: [
              Icon(Icons.show_chart_rounded, size: 13, color: Colors.white54),
              SizedBox(width: 5),
              Text(
                'ADVANTAGE TIMELINE',
                style: TextStyle(
                  fontSize: 10,
                  fontWeight: FontWeight.w700,
                  letterSpacing: 0.8,
                  color: Colors.white54,
                ),
              ),
            ],
          ),
          const SizedBox(height: 6),
          ClipRRect(
            borderRadius: BorderRadius.circular(7),
            child: SizedBox(
              height: 78,
              child: LayoutBuilder(
                builder: (context, constraints) => GestureDetector(
                  onTapDown: onSelectPly == null
                      ? null
                      : (details) {
                          final ratio = (details.localPosition.dx /
                                  constraints.maxWidth)
                              .clamp(0.0, 1.0);
                          final idx = (ratio * (history.length - 1)).round();
                          final ply =
                              (history[idx]['ply'] as num?)?.toInt() ?? idx + 1;
                          onSelectPly!(ply);
                        },
                  child: CustomPaint(
                    painter: _EvalChartPainter(
                      values: values,
                      history: history,
                      selectedPly: selectedPly,
                      palette: p,
                    ),
                  ),
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _EvalChartPainter extends CustomPainter {
  final List<double> values;
  final List<Map<String, dynamic>> history;
  final int? selectedPly;
  final ChessPalette palette;

  _EvalChartPainter({
    required this.values,
    required this.history,
    required this.selectedPly,
    required this.palette,
  });

  @override
  void paint(Canvas canvas, Size size) {
    canvas.drawRect(Offset.zero & size, Paint()..color = palette.canvas);
    final midY = size.height / 2;
    final stepX = values.length > 1 ? size.width / (values.length - 1) : 0.0;

    final path = Path()..moveTo(0, midY);
    final line = Path();
    for (var i = 0; i < values.length; i++) {
      final x = i * stepX;
      final y = midY - values[i] * (midY - 5);
      path.lineTo(x, y);
      if (i == 0) {
        line.moveTo(x, y);
      } else {
        line.lineTo(x, y);
      }
    }
    path
      ..lineTo(size.width, midY)
      ..close();

    canvas.drawPath(
      path,
      Paint()
        ..shader = LinearGradient(
          begin: Alignment.topCenter,
          end: Alignment.bottomCenter,
          colors: [
            Colors.white.withValues(alpha: 0.65),
            palette.accent.withValues(alpha: 0.12),
          ],
        ).createShader(Offset.zero & size),
    );
    canvas.drawLine(
      Offset(0, midY),
      Offset(size.width, midY),
      Paint()
        ..color = Colors.white24
        ..strokeWidth = 1,
    );
    canvas.drawPath(
      line,
      Paint()
        ..color = palette.accent
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.8,
    );

    for (var i = 0; i < values.length; i++) {
      final cls = history[i]['class'] as String?;
      final ply = (history[i]['ply'] as num?)?.toInt();
      final x = i * stepX;
      final y = midY - values[i] * (midY - 5);
      if (cls == 'blunder' || cls == 'mistake') {
        canvas.drawCircle(
          Offset(x, y),
          3.4,
          Paint()..color = cls == 'blunder' ? palette.threat : palette.maia,
        );
      }
      if (selectedPly != null && ply == selectedPly) {
        canvas.drawLine(
          Offset(x, 0),
          Offset(x, size.height),
          Paint()
            ..color = palette.info
            ..strokeWidth = 1.6,
        );
      }
    }
  }

  @override
  bool shouldRepaint(covariant _EvalChartPainter old) =>
      old.values.length != values.length ||
      old.selectedPly != selectedPly ||
      old.palette != palette;
}
