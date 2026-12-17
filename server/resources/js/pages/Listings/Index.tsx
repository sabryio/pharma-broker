import { createClient } from '@contract/client';
import type { Listing } from '@contract/contract';
import { ListingsPage } from '@contract/pages/ListingsPage';

type Offer = {
    id: number;
    message_id: number;
    medication_name: string;
    quantity: string | null;
    price: string | null;
    confidence: number;
    created_at: string;
    updated_at: string;
};

type Request = Omit<Offer, 'price'> & { target_price: string | null };

type Props = {
    offers: Offer[];
    requests: Request[];
    apiUrl: string;
};

export default function Index({ offers, requests, apiUrl }: Props) {
    const listings: Listing[] = [
        ...offers.map((offer) => ({ ...offer, kind: 'offer' as const })),
        ...requests.map((request) => ({
            id: request.id,
            message_id: request.message_id,
            kind: 'request' as const,
            medication_name: request.medication_name,
            quantity: request.quantity,
            price: request.target_price,
            confidence: request.confidence,
            created_at: request.created_at,
            updated_at: request.updated_at,
        })),
    ];

    return <ListingsPage client={createClient(apiUrl)} initialListings={listings} />;
}
