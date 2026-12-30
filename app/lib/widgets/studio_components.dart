import 'package:flutter/material.dart';
import 'theme.dart';

/// Clean matte backdrop — no glowing orbs, gradients, or visual noise.
class GlassBackdrop extends StatelessWidget {
  final Widget child;
  const GlassBackdrop({super.key, required this.child});

  @override
  Widget build(BuildContext context) {
    final p = ChessPalette.of(context);
    return ColoredBox(color: p.canvas, child: child);
  }
}

/// Crisp matte panel with subtle 1px hairline border (Swiss-editorial style).
class GlassPanel extends StatelessWidget {
  final Widget child;
  final EdgeInsetsGeometry? padding;
  final double borderRadius;
  final double blur;
  final double opacity;
  final Color? borderColor;

  const GlassPanel({
    super.key,
    required this.child,
    this.padding,
    this.borderRadius = 10,
    this.blur = 0,
    this.opacity = 1,
    this.borderColor,
  });

  @override
  Widget build(BuildContext context) {
    final p = ChessPalette.of(context);
    return Container(
      padding: padding,
      decoration: BoxDecoration(
        color: p.surface,
        borderRadius: BorderRadius.circular(borderRadius),
        border: Border.all(color: borderColor ?? p.border, width: 1),
      ),
      child: child,
    );
  }
}

/// Compact keycap label (e.g. `F`, `W`, `B`).
class KbdBadge extends StatelessWidget {
  final String label;
  final Color? color;
  const KbdBadge(this.label, {super.key, this.color});

  @override
  Widget build(BuildContext context) {
    final p = ChessPalette.of(context);
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 4.5, vertical: 1),
      decoration: BoxDecoration(
        color: p.canvas,
        borderRadius: BorderRadius.circular(4),
        border: Border.all(color: p.border, width: 0.9),
      ),
      child: Text(
        label,
        style: TextStyle(
          fontSize: 9.5,
          fontWeight: FontWeight.w600,
          fontFamily: 'monospace',
          color: color ?? Colors.white60,
          height: 1.2,
        ),
      ),
    );
  }
}

/// Clean status dot with subtle pulse only when actively running.
class LiveStatusDot extends StatefulWidget {
  final Color color;
  final bool pulsing;
  final double size;
  const LiveStatusDot({
    super.key,
    required this.color,
    this.pulsing = false,
    this.size = 7,
  });

  @override
  State<LiveStatusDot> createState() => _LiveStatusDotState();
}

class _LiveStatusDotState extends State<LiveStatusDot>
    with SingleTickerProviderStateMixin {
  late final AnimationController _ctrl = AnimationController(
    vsync: this,
    duration: const Duration(milliseconds: 1100),
  );

  @override
  void initState() {
    super.initState();
    if (widget.pulsing) _ctrl.repeat(reverse: true);
  }

  @override
  void didUpdateWidget(covariant LiveStatusDot old) {
    super.didUpdateWidget(old);
    if (widget.pulsing && !_ctrl.isAnimating) {
      _ctrl.repeat(reverse: true);
    } else if (!widget.pulsing && _ctrl.isAnimating) {
      _ctrl.stop();
      _ctrl.value = 1;
    }
  }

  @override
  void dispose() {
    _ctrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => AnimatedBuilder(
    animation: _ctrl,
    builder: (_, _) => Container(
      width: widget.size,
      height: widget.size,
      decoration: BoxDecoration(
        shape: BoxShape.circle,
        color: widget.pulsing
            ? widget.color.withValues(alpha: 0.5 + _ctrl.value * 0.5)
            : widget.color,
      ),
    ),
  );
}

/// Flat bordered toolbar icon button with crisp hover state.
class StudioIconButton extends StatelessWidget {
  final IconData icon;
  final String tooltip;
  final VoidCallback onPressed;
  final Color? color;
  final bool active;
  final double size;

  const StudioIconButton({
    super.key,
    required this.icon,
    required this.tooltip,
    required this.onPressed,
    this.color,
    this.active = false,
    this.size = 28,
  });

  @override
  Widget build(BuildContext context) {
    final p = ChessPalette.of(context);
    final fg = color ?? (active ? p.accent : const Color(0xffb5bcc7));
    return Tooltip(
      message: tooltip,
      child: Material(
        color: active ? p.accentSoft : p.surfaceElevated,
        borderRadius: BorderRadius.circular(7),
        child: InkWell(
          onTap: onPressed,
          borderRadius: BorderRadius.circular(7),
          hoverColor: p.accentSoft,
          child: Container(
            width: size,
            height: size,
            alignment: Alignment.center,
            decoration: BoxDecoration(
              borderRadius: BorderRadius.circular(7),
              border: Border.all(
                color: active ? p.accent.withValues(alpha: 0.6) : p.border,
                width: 0.9,
              ),
            ),
            child: Icon(icon, size: 15.5, color: fg),
          ),
        ),
      ),
    );
  }
}

/// Minimalist flat architectural Rook emblem for ChessMaster (zero AI glow).
class BrandMark extends StatelessWidget {
  final double size;
  const BrandMark({super.key, this.size = 28});

  @override
  Widget build(BuildContext context) {
    final p = ChessPalette.of(context);
    return Container(
      width: size,
      height: size,
      decoration: BoxDecoration(
        color: const Color(0xff1a1d22),
        borderRadius: BorderRadius.circular(size * 0.22),
        border: Border.all(color: p.border, width: 1),
      ),
      child: ClipRRect(
        borderRadius: BorderRadius.circular(size * 0.22 - 1),
        child: CustomPaint(painter: _RookLogoPainter(tile: p.accent)),
      ),
    );
  }
}

class _RookLogoPainter extends CustomPainter {
  final Color tile;
  const _RookLogoPainter({required this.tile});

  @override
  void paint(Canvas canvas, Size size) {
    final w = size.width;
    final h = size.height;

    // Subtle 2x2 classic board tile accent behind the rook
    final tilePaint = Paint()..color = tile.withValues(alpha: 0.22);
    canvas.drawRect(Rect.fromLTWH(w / 2, 0, w / 2, h / 2), tilePaint);
    canvas.drawRect(Rect.fromLTWH(0, h / 2, w / 2, h / 2), tilePaint);

    Offset pt(double x, double y) => Offset(w * x, h * y);
    final rook = Path()
      ..moveTo(pt(0.24, 0.82).dx, pt(0.24, 0.82).dy)
      ..lineTo(pt(0.76, 0.82).dx, pt(0.76, 0.82).dy)
      ..lineTo(pt(0.76, 0.74).dx, pt(0.76, 0.74).dy)
      ..lineTo(pt(0.69, 0.69).dx, pt(0.69, 0.69).dy)
      ..lineTo(pt(0.64, 0.41).dx, pt(0.64, 0.41).dy)
      ..lineTo(pt(0.71, 0.34).dx, pt(0.71, 0.34).dy)
      ..lineTo(pt(0.71, 0.20).dx, pt(0.71, 0.20).dy)
      ..lineTo(pt(0.60, 0.20).dx, pt(0.60, 0.20).dy)
      ..lineTo(pt(0.60, 0.28).dx, pt(0.60, 0.28).dy)
      ..lineTo(pt(0.55, 0.28).dx, pt(0.55, 0.28).dy)
      ..lineTo(pt(0.55, 0.20).dx, pt(0.55, 0.20).dy)
      ..lineTo(pt(0.45, 0.20).dx, pt(0.45, 0.20).dy)
      ..lineTo(pt(0.45, 0.28).dx, pt(0.45, 0.28).dy)
      ..lineTo(pt(0.40, 0.28).dx, pt(0.40, 0.28).dy)
      ..lineTo(pt(0.40, 0.20).dx, pt(0.40, 0.20).dy)
      ..lineTo(pt(0.29, 0.20).dx, pt(0.29, 0.20).dy)
      ..lineTo(pt(0.29, 0.34).dx, pt(0.29, 0.34).dy)
      ..lineTo(pt(0.36, 0.41).dx, pt(0.36, 0.41).dy)
      ..lineTo(pt(0.31, 0.69).dx, pt(0.31, 0.69).dy)
      ..lineTo(pt(0.24, 0.74).dx, pt(0.24, 0.74).dy)
      ..close();

    // Crisp warm ivory solid fill
    canvas.drawPath(rook, Paint()..color = const Color(0xfff2efe9));

    // Flat right-half shadow plane for crisp architectural readability
    canvas.save();
    canvas.clipPath(rook);
    canvas.drawRect(
      Rect.fromLTWH(w * 0.5, 0, w * 0.5, h),
      Paint()..color = const Color(0x22000000),
    );
    canvas.restore();
  }

  @override
  bool shouldRepaint(covariant _RookLogoPainter old) => old.tile != tile;
}

/// Clean uppercase section label.
class SectionLabel extends StatelessWidget {
  final IconData icon;
  final String text;
  final Color? color;
  final Widget? trailing;
  const SectionLabel({
    super.key,
    required this.icon,
    required this.text,
    this.color,
    this.trailing,
  });

  @override
  Widget build(BuildContext context) {
    final fg = color ?? const Color(0xff8e96a4);
    return Row(
      children: [
        Icon(icon, size: 12, color: fg),
        const SizedBox(width: 5),
        Expanded(
          child: Text(
            text.toUpperCase(),
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              fontSize: 10,
              fontWeight: FontWeight.w700,
              letterSpacing: 0.7,
              color: fg,
            ),
          ),
        ),
        ?trailing,
      ],
    );
  }
}

/// Understated flat metric badge.
class MetricPill extends StatelessWidget {
  final String text;
  final Color? color;
  const MetricPill(this.text, {super.key, this.color});

  @override
  Widget build(BuildContext context) {
    final p = ChessPalette.of(context);
    final fg = color ?? const Color(0xffc9ced6);
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 6.5, vertical: 2.5),
      decoration: BoxDecoration(
        color: p.surfaceElevated,
        borderRadius: BorderRadius.circular(5),
        border: Border.all(color: p.border, width: 0.8),
      ),
      child: Text(
        text,
        style: TextStyle(
          fontSize: 10.5,
          fontWeight: FontWeight.w600,
          fontFamily: 'monospace',
          color: fg,
        ),
      ),
    );
  }
}
