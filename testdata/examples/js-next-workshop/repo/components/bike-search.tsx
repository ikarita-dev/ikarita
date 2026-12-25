"use client";

// The list of the bikes with a search field.
import { useState } from "react";

type Bike = { id: number; brand: string };

export function BikeSearch({ bikes }: { bikes: Bike[] }) {
  const [found, setFound] = useState(bikes);
  const search = async (text: string) => {
    const answer = await fetch(`/api/bikes?text=${encodeURIComponent(text)}`);
    setFound(await answer.json());
  };
  return <><input onChange={(event) => search(event.target.value)} />{found.map((bike) => <a key={bike.id} href={`/bikes/${bike.id}`}>{bike.brand}</a>)}</>;
}
