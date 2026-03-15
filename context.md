This is a game in the same style as EndlessATC but the twist is we will take live plane data into account. We will essentially be manning a frequency or tower and as planes call to our frequency (or enter our airspace) they can become vectorable by us. 

The end goal is to compare actual routing results with what users do in the game. If the simulation is accurate enough, we should see very similar behavior as real life.

The goal for the game is to be on steam, I don't think I want a browser version. This will be a simple 2d game but i'd like it to be very perfomant on the backend.

## Next Steps:
1. ✅ **Core Game Engine**: Macroquad + Rust setup complete
2. ✅ **Airport Infrastructure**: LAX/JFK runway layouts with detailed zoom view
3. ✅ **Code Modularization**: Clean module structure with comprehensive tests (18 tests passing)
4. **Aircraft System**: Add aircraft symbols, movement, and basic simulation
5. **Input System**: Mouse/keyboard controls for ATC operations  
6. **Live Data Integration**: Connect to real aircraft data feeds (ADS-B/OpenSky API)
7. **ATC Controls**: Flight strips, clearances, and vectoring commands
8. **Steam Integration**: Prepare for Steam distribution

## Code Structure:
- `src/airports.rs`: Airport and runway data structures with rendering
- `src/radar.rs`: Radar display components (range rings, compass rose, sweep)
- `src/game.rs`: Main game state management and sample data
- `src/main.rs`: Entry point and game loop
- **18 comprehensive tests** covering all modules