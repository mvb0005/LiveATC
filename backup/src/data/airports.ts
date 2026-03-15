import { Airport } from '../types';

/**
 * Major US airports data with ICAO codes
 */
export const airports: Airport[] = [
    { iata: "ATL", icao: "KATL", name: "Hartsfield-Jackson Atlanta International Airport", city: "Atlanta", state: "GA", lat: 33.6367, lon: -84.4281 },
    { iata: "LAX", icao: "KLAX", name: "Los Angeles International Airport", city: "Los Angeles", state: "CA", lat: 33.9416, lon: -118.4085 },
    { iata: "ORD", icao: "KORD", name: "O'Hare International Airport", city: "Chicago", state: "IL", lat: 41.9786, lon: -87.9048 },
    { iata: "DFW", icao: "KDFW", name: "Dallas/Fort Worth International Airport", city: "Dallas-Fort Worth", state: "TX", lat: 32.8968, lon: -97.0380 },
    { iata: "DEN", icao: "KDEN", name: "Denver International Airport", city: "Denver", state: "CO", lat: 39.8561, lon: -104.6737 },
    { iata: "JFK", icao: "KJFK", name: "John F. Kennedy International Airport", city: "New York", state: "NY", lat: 40.6413, lon: -73.7781 },
    { iata: "SFO", icao: "KSFO", name: "San Francisco International Airport", city: "San Francisco", state: "CA", lat: 37.6188, lon: -122.3750 },
    { iata: "SEA", icao: "KSEA", name: "Seattle-Tacoma International Airport", city: "Seattle", state: "WA", lat: 47.4502, lon: -122.3088 },
    { iata: "LAS", icao: "KLAS", name: "Harry Reid International Airport", city: "Las Vegas", state: "NV", lat: 36.0840, lon: -115.1537 },
    { iata: "MCO", icao: "KMCO", name: "Orlando International Airport", city: "Orlando", state: "FL", lat: 28.4294, lon: -81.3089 }
];