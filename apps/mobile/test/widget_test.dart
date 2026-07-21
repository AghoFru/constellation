import 'package:constellation_mobile/main.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  testWidgets('companion begins with conservative privacy language', (
    tester,
  ) async {
    useTallSurface(tester);
    await tester.pumpWidget(const ConstellationApp());

    expect(find.text('Let your agent go first.'), findsOneWidget);
    await tester.drag(find.byType(ListView), const Offset(0, -300));
    await tester.pumpAndSettle();
    expect(
      find.text(
        'Your private traits stay home. Every real step requires your approval.',
      ),
      findsOneWidget,
    );
    expect(find.text('Open to an introduction'), findsNothing);
  });

  testWidgets('exploration returns a private proposal', (tester) async {
    useTallSurface(tester);
    await tester.pumpWidget(const ConstellationApp());
    await tester.tap(find.text('Visit North Harbor'));
    await tester.pump(const Duration(milliseconds: 901));

    expect(
      find.text('Rowan may belong in your constellation.'),
      findsOneWidget,
    );
    expect(find.text('Open to an introduction'), findsOneWidget);
  });
}

void useTallSurface(WidgetTester tester) {
  tester.view.physicalSize = const Size(800, 1200);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.resetPhysicalSize);
  addTearDown(tester.view.resetDevicePixelRatio);
}
