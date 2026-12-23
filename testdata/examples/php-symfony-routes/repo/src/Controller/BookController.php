<?php

namespace App\Controller;

use Symfony\Bridge\Twig\Attribute\Template;
use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Component\HttpFoundation\Request;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\Routing\Attribute\Route;

/**
 * Shows the books of the library and lends them.
 */
#[Route('/books', name: 'book_')]
final class BookController extends AbstractController
{
    #[Route('', name: 'list', methods: ['GET'])]
    #[Route('/page/{page<\d+>}', name: 'page', methods: ['GET'])]
    #[Template('book/list.html.twig')]
    public function list(int $page = 1): array
    {
        return ['page' => $page];
    }

    #[Route(path: '/{slug:book}', name: 'show', methods: [Request::METHOD_GET])]
    public function show(string $slug): Response
    {
        return $this->render('book/show.html.twig', ['slug' => $slug]);
    }

    #[Route('/{id}/loan', name: 'loan', methods: ['POST', 'DELETE'])]
    public function loan(int $id, Request $request): Response
    {
        $view = $request->isXmlHttpRequest() ? 'book/_loan.html.twig' : 'book/loan.html.twig';

        return $this->render($view);
    }
}
